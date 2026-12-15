pub(super) mod aggregate;
pub(super) mod facets;
pub(super) mod filters;
pub(super) mod helpers;
mod relation;
mod reverse;
use super::access;
use crate::CodegenError;
use appstruct_ir::{AppIr, EntityIr};
use filters::{
    filter_keys, filter_rules, filter_validation, parsed_value, primary_key, search_rule,
    supports_range,
};
use helpers::column_ident;
use proc_macro2::{Ident, TokenStream};
use quote::quote;

#[allow(clippy::too_many_lines)]
pub(super) fn list_support(
    ir: &AppIr,
    entity: &EntityIr,
    module: &syn::Ident,
    policy: &Ident,
) -> Result<TokenStream, CodegenError> {
    let filters = filter_rules(entity, module)?;
    let relation_filters = relation::filter_rules(ir, entity, module)?;
    let mut keys = filter_keys(entity);
    keys.extend(relation::filter_keys(ir, entity)?);
    let reverse_filters = reverse::rules(ir, entity, module, &mut keys)?;
    let validation = filter_validation(&keys);
    let search = search_rule(entity, module)?;
    let scope = access::scope(entity, module, &entity.access.list)?;
    let names = entity
        .fields
        .iter()
        .map(|field| field.rust_name.as_str())
        .collect::<Vec<_>>();
    Ok(quote! {
        use appstruct_runtime::{ListMeta, ListQuery, ListResponse, MAX_LIST_PAGE, list_page_is_valid};
        use sea_query::Condition;
        use crate::database::DatabaseExecutor as _;

        async fn filtered_select(state: &AppState, context: &RequestContext<'_>, query: &ListQuery) -> Result<crate::database::Select<#module::Model>, ApiError> {
            let _ = state;
            let request_time = chrono::Utc::now();
            let _ = request_time;
            #validation
            let mut select = #module::select();
            #scope
            #(#filters)*
            #(#relation_filters)*
            #(#reverse_filters)*
            #search
            if let Some(raw) = query.expression.as_deref() {
                let expression = appstruct_runtime::FilterExpression::parse(raw).map_err(ApiError::InvalidQuery)?;
                select = select.filter(crate::database::filter_expression::<#module::Model>(&expression, &|field| field_read_allowed(context, field))?);
            }
            Ok(select)
        }

        fn selected_fields(context: &RequestContext, raw: Option<&str>) -> Result<Vec<String>, ApiError> {
            let all = [#(#names),*];
            match raw {
                None => Ok(all.into_iter().filter(|field| field_read_allowed(context, field)).map(str::to_owned).collect()),
                Some(raw) if raw.is_empty() || raw.len() > 4096 => Err(ApiError::InvalidQuery("invalid fields projection".to_owned())),
                Some(raw) => {
                    let mut fields = Vec::new();
                    for name in raw.split(',') {
                        if !all.contains(&name) { return Err(ApiError::InvalidQuery(format!("unknown projected field `{name}`"))); }
                        if !field_read_allowed(context, name) { return Err(access_denied(context)); }
                        if fields.iter().any(|field| field == name) { return Err(ApiError::InvalidQuery("duplicate projected field".to_owned())); }
                        fields.push(name.to_owned());
                    }
                    Ok(fields)
                }
            }
        }

        async fn list(
            State(state): State<AppState>, headers: HeaderMap,
            axum::extract::Query(query): axum::extract::Query<ListQuery>,
        ) -> Result<Json<ListResponse<serde_json::Value>>, ApiError> {
            use sift_query::SearchEntity as _;
            let context = state.context(&headers).await?;
            if !state.extensions.#policy().can_list(&context).await? { return Err(access_denied(&context)); }
            let snapshot = state.database.begin().await?;
            snapshot.start_read_snapshot(context.tenant()).await?;
            let context = RequestContext::transaction_with_file(
                &snapshot, &state.mail, &state.file, &state.realtime, context.shared_actor(), context.tenant(),
            );
            let select = filtered_select(&state, &context, &query).await?;
            let fields = selected_fields(&context, query.fields.as_deref())?;
            let order = crate::database::resource_order::<#module::Model>(query.sort.as_deref(), |name| field_read_allowed(&context, name))?;
            if query.cursor.is_some() || query.limit.is_some() || query.direction.is_some() || query.count.is_some() {
                return Err(ApiError::InvalidQuery("use page and page_size for exact pagination".to_owned()));
            }
            let page = query.page.unwrap_or(1);
            let page_size = query.page_size.unwrap_or(25);
            if !list_page_is_valid(page, page_size) {
                return Err(ApiError::InvalidQuery(format!("`page` must be between 1 and {MAX_LIST_PAGE} and `page_size` must be between 1 and 100")));
            }
            let total = select.clone().count(&context).await?;
            let page = std::cmp::min(page, std::cmp::max(total.div_ceil(page_size), 1));
            let page_select = select.order_by(&order, &#module::Model::META, false).limit(page_size).offset((page - 1) * page_size);
            let data = #module::projected(page_select, &fields, &order)?.all(&context).await?
                .into_iter().map(|row| {
                    let mut value = row.json(&fields)?;
                    apply_field_masks(&context, &mut value);
                    Ok::<_, ApiError>(value)
                }).collect::<Result<Vec<_>, _>>()?;
            snapshot.commit().await?;
            Ok(Json(ListResponse { data, meta: ListMeta::Page { page, page_size, total, total_exact: None } }))
        }
    })
}
