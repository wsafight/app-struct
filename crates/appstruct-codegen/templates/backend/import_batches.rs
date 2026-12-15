use crate::{ApiError, RequestContext, database::{DatabaseExecutor, Sql, Transaction}};
use axum::http::HeaderMap;
use sqlx::Row;

#[derive(serde::Deserialize)]
pub(crate) struct HistoryPage { page: Option<i64> }

pub(crate) async fn history(
    axum::extract::State(state): axum::extract::State<crate::AppState>, headers: HeaderMap,
    axum::extract::Query(query): axum::extract::Query<HistoryPage>,
) -> Result<axum::Json<serde_json::Value>, ApiError> {
    let context = state.context(&headers).await?;
    let actor = context.actor().ok_or(ApiError::Unauthorized)?.id;
    let page = query.page.unwrap_or(1);
    if page < 1 { return Err(ApiError::InvalidQuery("expected a positive page".into())); }
    let result = context.fetch_optional(Sql::bind(
        "WITH tasks AS (SELECT batch_id, resource, operation, created_at,
                  jsonb_array_length(result->'succeeded') AS succeeded,
                  jsonb_array_length(result->'failed') AS failed
            FROM _appstruct_import_batches WHERE actor_id=$1 AND tenant_id IS NOT DISTINCT FROM $2),
          meta AS (SELECT count(*) AS total, LEAST($3::bigint, GREATEST(1,(count(*)+24)/25)) AS page FROM tasks),
          visible AS (SELECT * FROM tasks ORDER BY created_at DESC, batch_id DESC LIMIT 25 OFFSET (SELECT (page-1)*25 FROM meta))
         SELECT jsonb_build_object('meta',to_jsonb(meta),'data',COALESCE((SELECT jsonb_agg(visible ORDER BY created_at DESC, batch_id DESC) FROM visible),'[]')) AS history FROM meta",
        [actor.into(),context.tenant().into(),page.into()],
    )).await?.ok_or(ApiError::Internal)?;
    Ok(axum::Json(result.try_get("history")?))
}

pub(crate) fn key(headers: &HeaderMap) -> Result<uuid::Uuid, ApiError> {
    headers.get("Idempotency-Key").and_then(|value| value.to_str().ok())
        .and_then(|value| uuid::Uuid::parse_str(value).ok())
        .filter(|key| matches!(key.get_version_num(), 4 | 7))
        .ok_or_else(|| ApiError::InvalidQuery("expected UUID v4/v7 Idempotency-Key".to_owned()))
}

fn scope(context: &RequestContext<'_>, resource: &str, key: uuid::Uuid) -> String {
    let actor = context.actor().map(|actor| actor.id);
    appstruct_runtime::sha256_hex(format!("{resource}\n{actor:?}\n{:?}\n{key}", context.tenant()))
}

pub(crate) async fn begin(
    transaction: &Transaction, context: &RequestContext<'_>, resource: &str, key: uuid::Uuid, body: &str,
) -> Result<Option<appstruct_runtime::BulkResult>, ApiError> {
    reserve(transaction,context,resource,key,"import",body).await
}

pub(crate) struct Change {
    pub key: uuid::Uuid,
    pub previous: Option<appstruct_runtime::BulkResult>,
}

pub(crate) async fn start_change(
    transaction: &Transaction, context: &RequestContext<'_>, headers: &HeaderMap, resource: &str,
    operation: &str, body: &serde_json::Value,
) -> Result<Change, ApiError> {
    let key = if headers.contains_key("Idempotency-Key") { key(headers)? } else { uuid::Uuid::now_v7() };
    let previous = reserve(transaction, context, resource, key, operation, &body.to_string()).await?;
    Ok(Change { key, previous })
}

async fn reserve(
    transaction: &Transaction, context: &RequestContext<'_>, resource: &str, key: uuid::Uuid, operation: &str, body: &str,
) -> Result<Option<appstruct_runtime::BulkResult>, ApiError> {
    let scope = scope(context, resource, key);
    let digest = appstruct_runtime::sha256_hex(format!("{operation}\n{body}"));
    transaction.execute(Sql::bind(
        "INSERT INTO \"_appstruct_import_batches\" (scope, request_digest, actor_id, tenant_id, resource, operation, batch_id) VALUES ($1, $2, $3, $4, $5, $6, $7) ON CONFLICT (scope) DO NOTHING",
        [scope.clone().into(), digest.clone().into(),context.actor().map(|actor|actor.id).into(),context.tenant().into(),resource.to_owned().into(),operation.to_owned().into(),key.into()],
    )).await?;
    let row = transaction.fetch_optional(Sql::bind(
        "SELECT request_digest, result FROM \"_appstruct_import_batches\" WHERE scope = $1 FOR UPDATE", [scope.into()],
    )).await?.ok_or(ApiError::Internal)?;
    if row.try_get::<String, _>("request_digest")? != digest {
        return Err(ApiError::Conflict("This batch was already used for different content".to_owned()));
    }
    row.try_get::<Option<serde_json::Value>, _>("result")?
        .map(|result| serde_json::from_value(result).map_err(|_| ApiError::Internal)).transpose()
}

pub(crate) async fn finish(
    transaction: &Transaction, context: &RequestContext<'_>, resource: &str, key: uuid::Uuid, result: &appstruct_runtime::BulkResult,
) -> Result<(), ApiError> {
    let value = serde_json::to_value(result).map_err(|_| ApiError::Internal)?;
    transaction.execute(Sql::bind(
        "UPDATE \"_appstruct_import_batches\" SET result = $2 WHERE scope = $1",
        [scope(context, resource, key).into(), value.into()],
    )).await?;
    Ok(())
}

pub(crate) async fn result(
    context: &RequestContext<'_>, resource: &str, key: uuid::Uuid,
) -> Result<appstruct_runtime::BulkResult, ApiError> {
    let row = context.database().fetch_optional(Sql::bind(
        "SELECT result FROM \"_appstruct_import_batches\" WHERE scope = $1", [scope(context, resource, key).into()],
    )).await?.ok_or(ApiError::NotFound)?;
    let result = row.try_get::<Option<serde_json::Value>, _>("result")?.ok_or(ApiError::NotFound)?;
    serde_json::from_value(result).map_err(|_| ApiError::Internal)
}
