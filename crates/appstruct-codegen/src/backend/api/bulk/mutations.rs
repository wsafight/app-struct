use super::{BulkContext, activity_event, audit_event};
use proc_macro2::TokenStream;
use quote::quote;

pub(super) fn restore(context: &BulkContext<'_>) -> TokenStream {
    let BulkContext {
        module,
        bulk_parse_id,
        policy,
        hooks,
        update_allowed,
        primary,
        entity_id,
        restore_scope,
        audit_enabled,
        activity_resource,
        file_update,
        ..
    } = context;
    let audit = audit_event(*audit_enabled, entity_id, primary, "restore");
    let activity = activity_event(*activity_resource, primary, "restored");
    let update_event = format!("{module}.updated");
    quote! {
        async fn restore(
            State(state): State<AppState>, headers: HeaderMap,
            Json(input): Json<BulkDeleteInput>,
        ) -> Result<Json<BulkResult>, ApiError> {
            let context = state.mutation_context(&headers).await?;
            if !bulk_request_size_is_valid(input.ids.len(), input.expected_revisions.len()) { return Err(ApiError::InvalidQuery(format!("bulk requests must contain between 1 and {MAX_BULK_ITEMS} ids"))); }
            let actor = context.shared_actor();
            let tenant = context.tenant();
            let transaction = state.begin_transaction(tenant).await?;
            let mut result = BulkResult { succeeded: Vec::new(), failed: Vec::new() };
            let mut restored = Vec::new();
            for id_text in &input.ids {
                let Some(expected) = input.expected_revisions.get(id_text).copied() else {
                    result.failed.push(bulk_failure(id_text, "precondition_required", "expected_revisions must include every id"));
                    continue;
                };
                let id = match #bulk_parse_id {
                    Ok(id) => id,
                    Err(error) => { result.failed.push(error.into_bulk_failure(id_text)); continue; }
                };
                let savepoint = transaction.begin().await?;
                let outcome: Result<#module::Model, ApiError> = async {
                    let context = RequestContext::transaction_with_file(&savepoint, &state.mail, &state.file, &state.realtime, actor.clone(), tenant);
                    let mut select = #module::select_by_id(id);
                    #restore_scope
                    let before = select.lock_exclusive().one(&savepoint).await?.ok_or(ApiError::NotFound)?;
                    if !state.extensions.#policy().can_read(&context, &before).await? {
                        return Err(ApiError::NotFound);
                    }
                    if before.revision != expected {
                        return Err(ApiError::ConcurrentModification);
                    }
                    let mut input = crate::api::#module::UpdateInput::default();
                    state.extensions.#hooks().before_update(&context, &before, &mut input).await?;
                    authorize_update_fields(&context, &input)?;
                    validate_update(&input)?;
                    let mut active = before.clone();
                    active.deleted_at = None;
                    active.revision = before.revision.checked_add(1).ok_or_else(|| sqlx::Error::Protocol("revision overflow".to_owned()))?;
                    let candidate = &active;
                    if !(#update_allowed) {
                        return Err(access_denied(&context));
                    }
                    if !state.extensions.#policy().can_update(&context, &before, &input, candidate).await? {
                        return Err(ApiError::Forbidden);
                    }
                    validate_candidate(&active)?;
                    let after = active.update(&savepoint).await?;
                    #file_update
                    state.extensions.#hooks().after_update(&context, &before, &after).await?;
                    #audit
                    #activity
                    Ok(after)
                }.await;
                match outcome {
                    Ok(model) => {
                        savepoint.commit().await?;
                        result.succeeded.push(id_text.clone());
                        restored.push(model);
                    }
                    Err(error) => {
                        savepoint.rollback().await?;
                        result.failed.push(error.into_bulk_failure(id_text));
                    }
                }
            }
            transaction.commit().await?;
            for model in &restored {
                publish_realtime_event(&state, &context, #update_event, model);
                run_after_commit(&state, crate::HookOperation::Update, model, actor.clone(), tenant).await;
            }
            Ok(Json(result))
        }
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn update(context: &BulkContext<'_>) -> TokenStream {
    let BulkContext {
        module,
        primary,
        bulk_parse_id,
        hooks,
        policy,
        update_allowed,
        updates,
        read_scope,
        audit_enabled,
        entity_id,
        activity_resource,
        file_update,
        ..
    } = context;
    let audit = audit_event(*audit_enabled, entity_id, primary, "update");
    let activity = activity_event(*activity_resource, primary, "updated");
    let update_event = format!("{module}.updated");
    quote! {
        async fn bulk_update(
            State(state): State<AppState>, headers: HeaderMap,
            Json(body): Json<serde_json::Value>,
        ) -> Result<Json<BulkResult>, ApiError> {
            let context = state.mutation_context(&headers).await?;
            let mut input: BulkUpdateInput<UpdateInput> = serde_json::from_value(body.clone()).map_err(|_| ApiError::InvalidQuery("invalid bulk update".into()))?;
            if !bulk_request_size_is_valid(input.ids.len(), input.expected_revisions.len()) { return Err(ApiError::InvalidQuery(format!("bulk requests must contain between 1 and {MAX_BULK_ITEMS} ids"))); }
            authorize_update_fields(&context, &input.patch)?;
            state.extensions.#hooks().before_validate_update(&context, &mut input.patch).await?;
            validate_update(&input.patch)?;
            let actor = context.shared_actor();
            let tenant = context.tenant();
            let transaction = state.begin_transaction(tenant).await?;
            let batch = crate::import_batches::start_change(&transaction, &context, &headers, #entity_id, "update", &body).await?;
            if let Some(result) = batch.previous { return Ok(Json(result)); }
            let mut result = BulkResult { succeeded: Vec::new(), failed: Vec::new() };
            let mut updated = Vec::new();
            for id_text in &input.ids {
                let Some(expected) = input.expected_revisions.get(id_text).copied() else {
                    result.failed.push(bulk_failure(id_text, "precondition_required", "expected_revisions must include every id"));
                    continue;
                };
                let id = match #bulk_parse_id {
                    Ok(id) => id,
                    Err(error) => { result.failed.push(error.into_bulk_failure(id_text)); continue; }
                };
                let savepoint = transaction.begin().await?;
                let outcome: Result<#module::Model, ApiError> = async {
                    let context = RequestContext::transaction_with_file(&savepoint, &state.mail, &state.file, &state.realtime, actor.clone(), tenant);
                    let mut select = #module::select_by_id(id);
                    #read_scope
                    let before = select.lock_exclusive().one(&savepoint).await?.ok_or(ApiError::NotFound)?;
                    if !state.extensions.#policy().can_read(&context, &before).await? {
                        return Err(ApiError::NotFound);
                    }
                    if before.revision != expected {
                        return Err(ApiError::ConcurrentModification);
                    }
                    let mut input = input.patch.clone();
                    state.extensions.#hooks().before_update(&context, &before, &mut input).await?;
                    authorize_update_fields(&context, &input)?;
                    validate_update(&input)?;
                    let mut active = before.clone();
                    #(#updates)*
                    active.revision = before.revision.checked_add(1).ok_or_else(|| sqlx::Error::Protocol("revision overflow".to_owned()))?;
                    let candidate = &active;
                    if !(#update_allowed) {
                        return Err(access_denied(&context));
                    }
                    if !state.extensions.#policy().can_update(&context, &before, &input, candidate).await? {
                        return Err(ApiError::Forbidden);
                    }
                    validate_relations(&state, &context, &active).await?;
                    validate_candidate(&active)?;
                    let after = active.update(&savepoint).await?;
                    #file_update
                    state.extensions.#hooks().after_update(&context, &before, &after).await?;
                    #audit
                    #activity
                    Ok(after)
                }.await;
                match outcome {
                    Ok(model) => {
                        savepoint.commit().await?;
                        result.succeeded.push(id_text.clone());
                        updated.push(model);
                    }
                    Err(error) => {
                        savepoint.rollback().await?;
                        result.failed.push(error.into_bulk_failure(id_text));
                    }
                }
            }
            crate::import_batches::finish(&transaction, &context, #entity_id, batch.key, &result).await?;
            transaction.commit().await?;
            for model in &updated {
                publish_realtime_event(&state, &context, #update_event, model);
                run_after_commit(&state, crate::HookOperation::Update, model, actor.clone(), tenant).await;
            }
            Ok(Json(result))
        }
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn delete(context: &BulkContext<'_>) -> TokenStream {
    let BulkContext {
        module,
        bulk_parse_id,
        hooks,
        policy,
        read_scope,
        delete_allowed,
        primary,
        audit_enabled,
        entity_id,
        soft_delete,
        activity_resource,
        file_delete,
        ..
    } = context;
    let audit = audit_event(*audit_enabled, entity_id, primary, "delete");
    let activity = activity_event(*activity_resource, primary, "deleted");
    let delete_event = format!("{module}.deleted");
    let delete_model = if *soft_delete {
        quote! {
            let mut active = model.clone();
            active.deleted_at = Some(chrono::Utc::now());
            active.revision = model.revision.checked_add(1)
                .ok_or_else(|| sqlx::Error::Protocol("revision overflow".to_owned()))?;
            validate_candidate(&active)?;
            active.update(&savepoint).await?
        }
    } else {
        quote! {
            let deleted = model.clone();
            model.delete(&savepoint).await?;
            #file_delete
            deleted
        }
    };
    quote! {
        async fn bulk_delete(
            State(state): State<AppState>, headers: HeaderMap,
            Json(body): Json<serde_json::Value>,
        ) -> Result<Json<BulkResult>, ApiError> {
            let context = state.mutation_context(&headers).await?;
            let input: BulkDeleteInput = serde_json::from_value(body.clone()).map_err(|_| ApiError::InvalidQuery("invalid bulk delete".into()))?;
            if !bulk_request_size_is_valid(input.ids.len(), input.expected_revisions.len()) { return Err(ApiError::InvalidQuery(format!("bulk requests must contain between 1 and {MAX_BULK_ITEMS} ids"))); }
            let actor = context.shared_actor();
            let tenant = context.tenant();
            let transaction = state.begin_transaction(tenant).await?;
            let batch = crate::import_batches::start_change(&transaction, &context, &headers, #entity_id, "delete", &body).await?;
            if let Some(result) = batch.previous { return Ok(Json(result)); }
            let mut result = BulkResult { succeeded: Vec::new(), failed: Vec::new() };
            let mut deleted_models = Vec::new();
            for id_text in &input.ids {
                let Some(expected) = input.expected_revisions.get(id_text).copied() else {
                    result.failed.push(bulk_failure(id_text, "precondition_required", "expected_revisions must include every id"));
                    continue;
                };
                let id = match #bulk_parse_id {
                    Ok(id) => id,
                    Err(error) => { result.failed.push(error.into_bulk_failure(id_text)); continue; }
                };
                let savepoint = transaction.begin().await?;
                let outcome: Result<#module::Model, ApiError> = async {
                    let context = RequestContext::transaction_with_file(&savepoint, &state.mail, &state.file, &state.realtime, actor.clone(), tenant);
                    let mut select = #module::select_by_id(id);
                    #read_scope
                    let model = select.lock_exclusive().one(&savepoint).await?.ok_or(ApiError::NotFound)?;
                    if !state.extensions.#policy().can_read(&context, &model).await? {
                        return Err(ApiError::NotFound);
                    }
                    if model.revision != expected {
                        return Err(ApiError::ConcurrentModification);
                    }
                    if !(#delete_allowed) {
                        return Err(access_denied(&context));
                    }
                    if !state.extensions.#policy().can_delete(&context, &model).await? {
                        return Err(ApiError::Forbidden);
                    }
                    state.extensions.#hooks().before_delete(&context, &model).await?;
                    let deleted = { #delete_model };
                    state.extensions.#hooks().after_delete(&context, &deleted).await?;
                    #audit
                    #activity
                    Ok(deleted)
                }.await;
                match outcome {
                    Ok(model) => {
                        savepoint.commit().await?;
                        result.succeeded.push(id_text.clone());
                        deleted_models.push(model);
                    }
                    Err(error) => {
                        savepoint.rollback().await?;
                        result.failed.push(error.into_bulk_failure(id_text));
                    }
                }
            }
            crate::import_batches::finish(&transaction, &context, #entity_id, batch.key, &result).await?;
            transaction.commit().await?;
            for model in &deleted_models {
                publish_realtime_event(&state, &context, #delete_event, model);
                run_after_commit(&state, crate::HookOperation::Delete, model, actor.clone(), tenant).await;
            }
            Ok(Json(result))
        }
    }
}

pub(super) fn targets(source: &BulkContext<'_>, read_allowed: &TokenStream) -> TokenStream {
    let BulkContext {
        primary,
        policy,
        update_allowed,
        delete_allowed,
        updates,
        ..
    } = source;
    quote! {
        #[derive(Deserialize)]
        #[serde(tag="operation", rename_all="snake_case", deny_unknown_fields)]
        enum TargetOperation { Update { patch: UpdateInput }, Delete }

        async fn bulk_targets(
            State(state): State<AppState>, headers: HeaderMap,
            axum::extract::Query(query): axum::extract::Query<ListQuery>,
            Json(operation): Json<TargetOperation>,
        ) -> Result<Json<serde_json::Value>, ApiError> {
            let context = state.mutation_context(&headers).await?;
            let snapshot = state.database.begin().await?;
            snapshot.start_read_snapshot(context.tenant()).await?;
            let context = RequestContext::transaction_with_file(
                &snapshot, &state.mail, &state.file, &state.realtime, context.shared_actor(), context.tenant(),
            );
            let policy = state.extensions.#policy();
            if !policy.can_list(&context).await? { return Err(access_denied(&context)); }
            if let TargetOperation::Update { patch } = &operation {
                authorize_update_fields(&context, patch)?;
                validate_update(patch)?;
            }
            let models = filtered_select(&state, &context, &query).await?.all(&context).await?;
            let matched = models.len();
            let mut versions = BTreeMap::new();
            let mut unreadable = 0usize;
            let mut forbidden = 0usize;
            for model in models {
                if !(#read_allowed) || !policy.can_read(&context, &model).await? {
                    unreadable += 1;
                    continue;
                }
                let allowed = match &operation {
                    TargetOperation::Delete => (#delete_allowed) && policy.can_delete(&context, &model).await?,
                    TargetOperation::Update { patch } => {
                        let input = patch.clone();
                        let before = &model;
                        let mut active = model.clone();
                        #(#updates)*
                        let candidate = &active;
                        (#update_allowed) && validate_candidate(candidate).is_ok() && policy.can_update(&context, before, patch, candidate).await?
                    }
                };
                if allowed { versions.insert(model.#primary.to_string(), model.revision); } else { forbidden += 1; }
            }
            snapshot.commit().await?;
            Ok(Json(serde_json::json!({"matched":matched,"versions":versions,"skipped":{"unreadable":unreadable,"not_allowed":forbidden}})))
        }
    }
}
