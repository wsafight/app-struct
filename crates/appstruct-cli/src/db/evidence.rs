use super::render::Draft;
use appstruct_migrate::{IntrospectedColumn, IntrospectedSchema};
use serde::Serialize;
use serde_json::{Value, json};
use std::fmt::Write;
use std::process::ExitCode;

const PREFIX: &str = "# appstruct.catalog: ";

#[derive(Serialize)]
pub(super) struct Review {
    facts: Value,
    requires_confirmation: [&'static str; 3],
    unknown: Vec<String>,
}

pub(super) fn select(
    schema: &IntrospectedSchema,
    names: &[String],
) -> Result<IntrospectedSchema, ExitCode> {
    let mut selected = schema.clone();
    if names.is_empty() {
        return Ok(selected);
    }
    for name in names {
        if !schema.tables.iter().any(|table| table.name == *name)
            && !schema.views.iter().any(|view| view.name == *name)
        {
            return Err(crate::report::fail(
                "AS6313",
                crate::report::ErrorCategory::Database,
                format!("Unknown or inaccessible relation `{name}`; no draft written"),
                crate::report::ExitClass::Database,
            ));
        }
    }
    selected.tables.retain(|table| names.contains(&table.name));
    selected.views.retain(|view| names.contains(&view.name));
    selected
        .foreign_keys
        .retain(|key| names.contains(&key.source_table));
    Ok(selected)
}

fn columns(items: &[IntrospectedColumn]) -> Vec<Value> {
    items
        .iter()
        .map(|column| {
            json!({
                "column":column.name,"type":column.udt_name,"type_schema":column.udt_schema,
                "domain":column.domain_name,"length":column.max_length,"enum":column.enum_values,
                "nullable":column.nullable,"identity":column.identity,"generated":column.generated,
                "has_default":column.default.is_some()
            })
        })
        .collect()
}

pub(super) fn collect(schema: &IntrospectedSchema, draft: &mut Draft) -> Review {
    let tables = schema.tables.iter().map(|table| {
        let indexes = table.indexes.iter().map(|index| json!({
            "name": index.name,"columns":index.columns,"unique":index.unique,"method":index.method
        })).collect::<Vec<_>>();
        json!({"table":table.name,"columns":columns(&table.columns),"primary_key":table.primary_key,
            "unique":table.unique_constraints,"indexes":indexes})
    }).collect::<Vec<_>>();
    let views = schema
        .views
        .iter()
        .map(|view| {
            json!({"view":view.name,"materialized":view.materialized,
        "columns":columns(&view.columns)})
        })
        .collect::<Vec<_>>();
    let keys = schema.foreign_keys.iter().map(|key| json!({"source":key.source_table,"columns":key.source_columns,
        "target_schema":key.target_schema,"target":key.target_table,"references":key.target_columns,"on_delete":key.on_delete})).collect::<Vec<_>>();
    let facts = json!({"schema":schema.name,"tables":tables,"views":views,"foreign_keys":keys});
    let _ = writeln!(draft.source, "\n{PREFIX}{facts}");
    Review {
        facts,
        requires_confirmation: ["business_relationships", "tenant_scope", "access_rules"],
        unknown: draft.warnings.clone(),
    }
}

pub(super) fn snapshot(source: &str) -> Option<String> {
    let mut records = source.lines().filter_map(|line| line.strip_prefix(PREFIX));
    let facts: Value = serde_json::from_str(records.next()?).ok()?;
    if records.next().is_some() || !facts["tables"].is_array() {
        return None;
    }
    serde_json::to_string_pretty(&facts).ok()
}
