use appstruct_ir::{AccessRuleIr, AppIr, EntityIr, GeneratedValueIr};
use serde::Serialize;
use serde_json::Value;
use std::{fs, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Decision {
    Allowed,
    Denied,
    RequiresRecord,
    RequiresTenant,
    RequiresEntitlement,
}

#[derive(Serialize)]
pub(super) struct Evaluation {
    pub(super) decision: Decision,
    pub(super) reasons: Vec<String>,
}

pub(super) struct Sample<'a> {
    pub(super) authenticated: bool,
    pub(super) roles: &'a [String],
    pub(super) actor_id: Option<uuid::Uuid>,
    pub(super) tenant_id: Option<uuid::Uuid>,
    pub(super) record: Option<&'a Value>,
}

#[derive(Serialize)]
pub(super) struct AccessRow {
    pub(super) entity: String,
    pub(super) operation: String,
    pub(super) field: Option<String>,
    pub(super) rule: AccessRuleIr,
    pub(super) declarative: Evaluation,
    pub(super) runtime_policy: &'static str,
}

pub(super) fn read_record(path: Option<&Path>) -> Result<Option<Value>, String> {
    let Some(path) = path else {
        return Ok(None);
    };
    if fs::metadata(path)
        .map_err(|_| "cannot inspect sample record")?
        .len()
        > 1_048_576
    {
        return Err("sample record must be at most 1 MiB".to_owned());
    }
    let source = fs::read(path).map_err(|_| "cannot read sample record")?;
    let value: Value =
        serde_json::from_slice(&source).map_err(|_| "sample record must be valid JSON")?;
    if !value.is_object() {
        return Err("sample record must be a JSON object".to_owned());
    }
    Ok(Some(value))
}

pub(super) fn matrix(ir: &AppIr, entity: &EntityIr, sample: &Sample<'_>) -> Vec<AccessRow> {
    let mut rows = Vec::new();
    for (operation, rule) in [
        ("list", &entity.access.list),
        ("read", &entity.access.read),
        ("create", &entity.access.create),
        ("update", &entity.access.update),
        ("delete", &entity.access.delete),
    ] {
        let mut item = row(entity, operation, None, rule, sample);
        if !["list", "read"].contains(&operation)
            && ir.entities.iter().any(|parent| {
                parent
                    .views
                    .aggregates
                    .iter()
                    .any(|aggregate| aggregate.child == entity.id)
            })
        {
            item.declarative = evaluation(
                Decision::Denied,
                "aggregate child writes must use the parent collection API",
            );
        }
        rows.push(item);
    }
    for field in &entity.fields {
        rows.push(row(
            entity,
            "field_read",
            Some(&field.api_name),
            &AccessRuleIr::All {
                rules: vec![
                    entity.access.read.clone(),
                    field.read_access.clone().unwrap_or(AccessRuleIr::Public),
                ],
            },
            sample,
        ));
        let mut write = row(
            entity,
            "field_write",
            Some(&field.api_name),
            &AccessRuleIr::All {
                rules: vec![
                    entity.access.update.clone(),
                    field.write_access.clone().unwrap_or(AccessRuleIr::Public),
                ],
            },
            sample,
        );
        if field.generated.is_some() || field.primary_key || entity.is_workflow_field(field) {
            write.declarative = evaluation(
                Decision::Denied,
                "field is generated, a primary key or managed by Workflow; ordinary update cannot write it",
            );
        }
        rows.push(write);
    }
    rows
}

fn row(
    entity: &EntityIr,
    operation: &str,
    field: Option<&str>,
    rule: &AccessRuleIr,
    sample: &Sample<'_>,
) -> AccessRow {
    let mut declared = evaluate(rule, entity, sample);
    if entity.tenant_scoped && declared.decision != Decision::Denied {
        if let Some(tenant) = sample.tenant_id {
            if let Some(record) = sample.record {
                let tenant_field = entity
                    .fields
                    .iter()
                    .find(|field| field.generated == Some(GeneratedValueIr::Tenant));
                match tenant_field
                    .and_then(|field| record.get(&field.api_name))
                    .and_then(Value::as_str)
                {
                    Some(value) if value == tenant.to_string() => declared.reasons.push(
                        "sample record matches tenant; membership still requires runtime verification"
                            .to_owned(),
                    ),
                    Some(_) => {
                        declared = evaluation(
                            Decision::Denied,
                            "sample record belongs to another tenant",
                        );
                    }
                    None => {
                        declared = evaluation(
                            Decision::RequiresRecord,
                            "sample record must include its tenant field",
                        );
                    }
                }
            } else {
                declared
                    .reasons
                    .push("tenant membership is checked at runtime".to_owned());
            }
        } else {
            declared = evaluation(
                Decision::RequiresTenant,
                "tenant-scoped resource requires an explicit tenant context",
            );
        }
    }
    AccessRow {
        entity: entity.id.0.clone(),
        operation: operation.to_owned(),
        field: field.map(str::to_owned),
        rule: rule.clone(),
        declarative: declared,
        runtime_policy: "not_evaluated",
    }
}

fn evaluate(rule: &AccessRuleIr, entity: &EntityIr, sample: &Sample<'_>) -> Evaluation {
    match rule {
        AccessRuleIr::Public => evaluation(Decision::Allowed, "public access is declared"),
        AccessRuleIr::Deny => evaluation(Decision::Denied, "access is explicitly denied"),
        AccessRuleIr::Authenticated => evaluation(
            if sample.authenticated {
                Decision::Allowed
            } else {
                Decision::Denied
            },
            "authentication is required",
        ),
        AccessRuleIr::Role { role } => evaluation(
            if sample.authenticated && sample.roles.contains(role) {
                Decision::Allowed
            } else {
                Decision::Denied
            },
            &format!("requires declared role `{role}`"),
        ),
        AccessRuleIr::Owner { field } => {
            let owner = entity
                .fields
                .iter()
                .find(|item| item.id == *field)
                .and_then(|item| sample.record.and_then(|record| record.get(&item.api_name)))
                .and_then(Value::as_str);
            match (sample.actor_id, owner) {
                _ if !sample.authenticated => {
                    evaluation(Decision::Denied, "owner access requires authentication")
                }
                (Some(actor), Some(owner)) => evaluation(
                    if owner == actor.to_string() {
                        Decision::Allowed
                    } else {
                        Decision::Denied
                    },
                    "compared sample actor ID with declared ownership relation",
                ),
                _ => evaluation(
                    Decision::RequiresRecord,
                    "owner access requires --actor-id and a sample record containing the ownership relation",
                ),
            }
        }
        AccessRuleIr::Entitlement { entitlement } => evaluation(
            Decision::RequiresEntitlement,
            &format!("active subscription must include entitlement `{entitlement}`"),
        ),
        AccessRuleIr::Any { rules } | AccessRuleIr::All { rules } => {
            let any = matches!(rule, AccessRuleIr::Any { .. });
            let evaluations = rules
                .iter()
                .map(|rule| evaluate(rule, entity, sample))
                .collect::<Vec<_>>();
            let decisive = if any {
                Decision::Allowed
            } else {
                Decision::Denied
            };
            let decision = if evaluations.iter().any(|item| item.decision == decisive) {
                decisive
            } else if evaluations
                .iter()
                .any(|item| item.decision == Decision::RequiresRecord)
            {
                Decision::RequiresRecord
            } else if any {
                Decision::Denied
            } else {
                Decision::Allowed
            };
            let mut reasons = vec![
                if any {
                    "at least one branch must allow access"
                } else {
                    "every branch must allow access"
                }
                .to_owned(),
            ];
            reasons.extend(evaluations.into_iter().flat_map(|item| item.reasons));
            Evaluation { decision, reasons }
        }
    }
}

fn evaluation(decision: Decision, reason: &str) -> Evaluation {
    Evaluation {
        decision,
        reasons: vec![reason.to_owned()],
    }
}
