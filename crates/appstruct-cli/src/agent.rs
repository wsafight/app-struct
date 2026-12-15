use crate::report;
use appstruct_compiler::CompileReport;
use serde_json::{Value, json};
use std::path::Path;
use std::process::ExitCode;

pub(crate) mod plan;

pub(crate) type Response = Result<Value, Value>;

pub(crate) fn output(response: Response) -> ExitCode {
    match response {
        Ok(value) => {
            if report::is_json() {
                report::success(&value);
            } else {
                report::write_json(&value);
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            report::write_json(&error);
            ExitCode::FAILURE
        }
    }
}

fn lookup(report: &CompileReport, object: &str) -> Response {
    let ir = &report.ir;
    for entity in &ir.entities {
        let name = &entity.api_name;
        let matches = |key: &str| object == key;
        let mut candidates = Vec::new();
        if matches(name) || object == entity.id.0 {
            candidates.push((
                name.clone(),
                json!(entity),
                format!("/api/{}/", entity.table_name),
                "resource",
            ));
        }
        for field in &entity.fields {
            let key = format!("{name}.fields.{}", field.api_name);
            if matches(&key) || matches(&format!("{name}.{}", field.api_name)) {
                candidates.push((
                    key,
                    json!(field),
                    format!("/api/{}/", entity.table_name),
                    "field",
                ));
            }
        }
        if let Some(workflow) = &entity.workflow {
            for transition in &workflow.transitions {
                let key = format!("{name}.workflow.transitions.{}", transition.name);
                if matches(&key) || matches(&format!("{name}.{}", transition.name)) {
                    candidates.push((
                        key,
                        json!(transition),
                        format!(
                            "/api/{}/{{id}}/_transitions/{}",
                            entity.table_name, transition.name
                        ),
                        "WorkflowActions",
                    ));
                }
            }
        }
        if candidates.len() > 1 {
            return Err(
                json!({"error":"ambiguous_object","candidates":candidates.iter().map(|item| &item.0).collect::<Vec<_>>()}),
            );
        }
        if let Some((key, declaration, api, component)) = candidates.pop() {
            let links = ir
                .relations
                .iter()
                .filter(|relation| relation.source == entity.id || relation.target == entity.id)
                .collect::<Vec<_>>();
            let input = ir.value_objects.iter().find(|value| {
                declaration["input"] == value.rust_name || declaration["input"] == value.id
            });
            return Ok(
                json!({"object":key,"source":report.definitions.get(&key),"declaration":declaration,
                "tenant_scoped":entity.tenant_scoped,"resource_access":entity.access,"api":api,"component":component,
                "relations":links,"input":input,"verify":["allowed_actor","denied_actor","tenant_boundary","stale_revision"]}),
            );
        }
    }
    let extensions = ir
        .commands
        .iter()
        .map(|item| ("commands", &item.rust_name, json!(item)))
        .chain(
            ir.queries
                .iter()
                .map(|item| ("queries", &item.rust_name, json!(item))),
        )
        .chain(
            ir.pages
                .iter()
                .map(|item| ("pages", &item.rust_name, json!(item))),
        )
        .chain(
            ir.value_objects
                .iter()
                .map(|item| ("value_objects", &item.rust_name, json!(item))),
        );
    for (kind, name, declaration) in extensions {
        let key = format!("{kind}.{name}");
        if object == key {
            return Ok(
                json!({"object":key,"source":report.definitions.get(&key),"declaration":declaration}),
            );
        }
    }
    Err(
        json!({"error":"unknown_object","object":object,"available":report.definitions.keys().collect::<Vec<_>>() }),
    )
}

pub(crate) fn context(project: &Path, object: &str) -> Response {
    let report = appstruct_compiler::compile_project_report(project)
        .map_err(|diagnostics| json!({"error":"validation_failed","diagnostics":diagnostics}))?;
    let mut result = lookup(&report, object)?;
    result["runtime_policy"] = json!("not_evaluated");
    result["edit"] = json!({"rules":result["source"]["file"],"custom_policy":"app/backend/","custom_ui":"app/web/","managed":"generated/"});
    Ok(result)
}
