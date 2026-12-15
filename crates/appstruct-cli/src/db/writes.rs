use appstruct_ir::{AccessRuleIr, EntityIr, GeneratedValueIr};
use serde_json::{Value, json};
use std::path::Path;

pub(super) fn check(project: &Path, name: &str) -> crate::agent::Response {
    let report = appstruct_compiler::compile_project_report(project)
        .map_err(|diagnostics| json!({"error":"validation_failed","diagnostics":diagnostics}))?;
    let entity = report
        .ir
        .entities
        .iter()
        .find(|entity| entity.api_name == name || entity.id.0 == name)
        .ok_or_else(|| json!({"error":"unknown_entity"}))?;
    let url = std::env::var("DATABASE_URL").map_err(|_| json!({"error":"missing_database_url"}))?;
    let mut database = appstruct_migrate::connect_database(&url)
        .map_err(|_| json!({"error":"connection_failed"}))?;
    let evidence = inspect(
        &mut database,
        entity,
        report.ir.tenant.enabled,
        report.ir.audit.enabled,
    )
    .map_err(|_| json!({"error":"catalog_check_failed"}))?;
    if evidence["blockers"].as_array().is_some_and(Vec::is_empty) {
        Ok(evidence)
    } else {
        Err(evidence)
    }
}

fn inspect(
    database: &mut postgres::Client,
    entity: &EntityIr,
    tenants: bool,
    audit: bool,
) -> Result<Value, postgres::Error> {
    let mut snapshot = database.build_transaction().read_only(true).start()?;
    snapshot.batch_execute("SET LOCAL search_path=pg_catalog; SET LOCAL statement_timeout='8s'")?;
    let table = &entity.table_name;
    let revision = entity
        .fields
        .iter()
        .find(|field| matches!(field.generated, Some(GeneratedValueIr::Revision)))
        .map(|field| field.column_name.as_str());
    let row = snapshot.query_one(
        "WITH target AS (SELECT to_regclass(format('public.%I', $1::text)) AS id)
         SELECT has_table_privilege(id,'SELECT'),has_table_privilege(id,'INSERT'),
                has_table_privilege(id,'UPDATE'),has_table_privilege(id,'DELETE'),
                EXISTS(SELECT 1 FROM pg_attribute WHERE attrelid=id AND attname=$2 AND attnotnull AND atttypid='int8'::regtype AND NOT attisdropped),
                EXISTS(SELECT 1 FROM pg_attribute WHERE attrelid=id AND attname='tenant_id' AND attnotnull AND atttypid='uuid'::regtype AND NOT attisdropped),
                has_table_privilege(to_regclass('public._appstruct_audit_events'),'INSERT')
         FROM target", &[table,&revision])?;
    let permits = |index: usize| row.get::<_, Option<bool>>(index).unwrap_or(false);
    let mut blockers = Vec::new();
    let mut operations = Vec::new();
    let access = &entity.access;
    for (index, name, rule) in [
        (1, "create", &access.create),
        (2, "update", &access.update),
        (3, "delete", &access.delete),
    ] {
        if *rule == AccessRuleIr::Deny {
            continue;
        }
        operations.push(name);
        if !permits(index) {
            blockers.push(format!("missing database grant for {name}"));
        }
    }
    if !operations.is_empty() {
        if !permits(0) {
            blockers.push("missing table SELECT".into());
        }
        if !permits(4) {
            blockers.push("missing non-null bigint revision column".into());
        }
        if (tenants && !entity.tenant_scoped) || (entity.tenant_scoped && !permits(5)) {
            blockers.push("unverified tenant scope".into());
        }
        if !audit || !entity.audit_enabled || !permits(6) {
            blockers.push("missing audit declaration, table or INSERT grant".into());
        }
    }
    Ok(
        json!({"entity":entity.id,"access":access,"operations":operations,"revision_column":revision,
        "blockers":blockers,"migration_authorized":false,"runtime_policy":"not_evaluated"}),
    )
}
