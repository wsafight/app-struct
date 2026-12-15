use super::Response;
use appstruct_ir::{AccessRuleIr, AppIr};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn collect_sources(
    project: &Path,
    path: &Path,
    paths: &mut BTreeSet<PathBuf>,
) -> std::io::Result<()> {
    let metadata = match std::fs::symlink_metadata(project.join(path)) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if metadata.is_symlink() {
        return Err(std::io::Error::other("source symlink unsupported"));
    }
    if metadata.is_file() {
        paths.insert(path.to_owned());
    } else if metadata.is_dir() {
        for entry in std::fs::read_dir(project.join(path))? {
            let name = entry?.file_name();
            if !matches!(
                name.to_str(),
                Some("target" | "node_modules" | "dist" | ".git" | ".env")
            ) {
                collect_sources(project, &path.join(name), paths)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn source_id(project: &Path) -> Result<String, Value> {
    let mut paths = appstruct_compiler::project_include_paths(project)
        .map_err(|diagnostics| json!({"error":"source_error","diagnostics":diagnostics}))?
        .into_iter()
        .collect::<BTreeSet<PathBuf>>();
    paths.insert("appstruct.yaml".into());
    for source in [
        "appstruct.lock",
        "app",
        "migrations",
        "scenarios",
        "tests",
        "rust-toolchain.toml",
    ] {
        collect_sources(project, Path::new(source), &mut paths)
            .map_err(|error| json!({"error":"source_error","message":error.to_string()}))?;
    }
    let mut hash = Sha256::new();
    for path in paths {
        let bytes = std::fs::read(project.join(&path))
            .map_err(|error| json!({"error":"source_error","message":error.to_string()}))?;
        hash.update(path.as_os_str().as_encoded_bytes());
        hash.update(Sha256::digest(bytes));
    }
    Ok(hex::encode(hash.finalize()))
}

fn access(ir: &AppIr) -> BTreeMap<String, &AccessRuleIr> {
    let mut rules = BTreeMap::new();
    for entity in &ir.entities {
        let name = &entity.api_name;
        let crud = &entity.access;
        for (key, rule) in [
            ("list", &crud.list),
            ("read", &crud.read),
            ("create", &crud.create),
            ("update", &crud.update),
            ("delete", &crud.delete),
        ] {
            rules.insert(format!("{name}.access.{key}"), rule);
        }
        for field in &entity.fields {
            for (key, rule) in [("read", &field.read_access), ("write", &field.write_access)] {
                if let Some(rule) = rule {
                    rules.insert(format!("{name}.fields.{}.{key}", field.api_name), rule);
                }
            }
        }
        if let Some(workflow) = &entity.workflow {
            for action in &workflow.transitions {
                rules.insert(
                    format!("{name}.workflow.transitions.{}", action.name),
                    &action.access,
                );
            }
        }
    }
    for operation in &ir.commands {
        rules.insert(
            format!("commands.{}", operation.rust_name),
            &operation.access,
        );
    }
    for operation in &ir.queries {
        rules.insert(
            format!("queries.{}", operation.rust_name),
            &operation.access,
        );
    }
    rules
}

fn allowed(policy: &AccessRuleIr, role: &str) -> Option<bool> {
    match policy {
        AccessRuleIr::Public | AccessRuleIr::Authenticated => Some(true),
        AccessRuleIr::Deny => Some(false),
        AccessRuleIr::Role { role: expected } => Some(expected == role),
        _ => None,
    }
}

fn permissions(before: &AppIr, after: &AppIr) -> Vec<Value> {
    let roles = before
        .auth
        .roles
        .iter()
        .chain(&after.auth.roles)
        .collect::<BTreeSet<_>>();
    let old = access(before);
    let new = access(after);
    old.keys()
        .chain(new.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|key| {
            let (left, right) = (old.get(key), new.get(key));
            if left == right {
                return None;
            }
            let mut lost = Vec::new();
            let mut gained = Vec::new();
            for role in &roles {
                match (
                    left.and_then(|rule| allowed(rule, role)),
                    right.and_then(|rule| allowed(rule, role)),
                ) {
                    (Some(true), Some(false)) => lost.push(role),
                    (Some(false), Some(true)) => gained.push(role),
                    _ => (),
                }
            }
            Some(json!({"object":key,"before":left,"after":right,"lost":lost,"gained":gained}))
        })
        .collect()
}

fn objects(ir: &AppIr) -> BTreeMap<String, Value> {
    let mut objects = BTreeMap::new();
    for entity in &ir.entities {
        let name = &entity.api_name;
        let mut resource = json!(entity);
        resource["fields"] = Value::Null;
        resource["workflow"]["transitions"] = Value::Null;
        objects.insert(name.clone(), resource);
        for field in &entity.fields {
            objects.insert(format!("{name}.fields.{}", field.api_name), json!(field));
        }
        if let Some(workflow) = &entity.workflow {
            for action in &workflow.transitions {
                objects.insert(
                    format!("{name}.workflow.transitions.{}", action.name),
                    json!(action),
                );
            }
        }
    }
    for value in &ir.value_objects {
        objects.insert(format!("value_objects.{}", value.rust_name), json!(value));
    }
    for item in &ir.commands {
        objects.insert(format!("commands.{}", item.rust_name), json!(item));
    }
    for item in &ir.queries {
        objects.insert(format!("queries.{}", item.rust_name), json!(item));
    }
    for item in &ir.pages {
        objects.insert(format!("pages.{}", item.rust_name), json!(item));
    }
    objects
}

fn files(ir: &AppIr) -> Result<BTreeMap<PathBuf, String>, Value> {
    appstruct_codegen::plan(ir)
        .map_err(|error| json!({"error":"generation_failed","message":error.to_string()}))
        .map(|items| {
            items
                .into_iter()
                .map(|item| {
                    (
                        item.relative_path,
                        hex::encode(Sha256::digest(item.content)),
                    )
                })
                .collect()
        })
}

fn changed<'item, Key: Ord, Item: PartialEq>(
    before: &'item BTreeMap<Key, Item>,
    after: &'item BTreeMap<Key, Item>,
) -> BTreeSet<&'item Key> {
    before
        .keys()
        .chain(after.keys())
        .filter(|key| before.get(*key) != after.get(*key))
        .collect()
}

fn compare(before: &AppIr, after: &AppIr) -> Response {
    let schema = |ir| {
        appstruct_migrate::extract(ir)
            .map_err(|error| json!({"error":"schema_error","message":error.to_string()}))
    };
    let database = appstruct_migrate::diff(&schema(before)?, &schema(after)?);
    let sql = if database.is_blocked() || database.is_empty() {
        None
    } else {
        Some(
            appstruct_migrate::migration_sql(&database)
                .map_err(|error| json!({"error":"sql_error","message":error}))?,
        )
    };
    let old = objects(before);
    let new = objects(after);
    let changes = changed(&old, &new)
        .into_iter()
        .map(|key| json!({"object":key,"before":old.get(key),"after":new.get(key)}))
        .collect::<Vec<_>>();
    let old_files = files(before)?;
    let new_files = files(after)?;
    let regeneration = changed(&old_files, &new_files);
    Ok(
        json!({"changes":changes,"permissions":permissions(before,after),"scope":"declarations_only",
        "database":{"changes":database.changes,"blocked":database.is_blocked(),"sql":sql,"lint":appstruct_migrate::lint_plan(&database)},
        "regenerate":regeneration,"unverified":["app/backend/","app/web/"],
        "verify":["authorized_and_denied_requests","tenant_boundary","form_and_sdk_contract","stale_revision"]}),
    )
}

pub(crate) fn run(project: &Path, baseline: &Path, expected: Option<&str>) -> Response {
    if !baseline.join("appstruct.yaml").is_file() {
        return Err(json!({"error":"baseline_required"}));
    }
    let sources = || Ok::<_, Value>([source_id(baseline)?, source_id(project)?]);
    let initial = sources()?;
    let compile = |path| {
        appstruct_compiler::compile_project(path)
            .map_err(|diagnostics| json!({"error":"validation_failed","diagnostics":diagnostics}))
    };
    let before = compile(baseline)?;
    let after = compile(project)?;
    let mut result = compare(&before, &after)?;
    let digest = hex::encode(Sha256::digest(
        serde_json::to_vec(&(&initial, &result)).expect("plan is JSON"),
    ));
    if expected.is_some_and(|id| id != digest) || sources()? != initial {
        return Err(json!({"error":"stale_plan"}));
    }
    result["plan_id"] = json!(digest);
    result["source_id"] = json!(initial[1]);
    result["baseline_id"] = json!(initial[0]);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn crm() -> tempfile::TempDir {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../starters/b2b-crm-ticketing");
        let project = tempfile::tempdir().unwrap();
        fs::create_dir(project.path().join("spec")).unwrap();
        for file in [
            "appstruct.yaml",
            "appstruct.lock",
            "spec/identity.yaml",
            "spec/crm.yaml",
            "spec/support.yaml",
        ] {
            if root.join(file).is_file() {
                fs::copy(root.join(file), project.path().join(file)).unwrap();
            }
        }
        project
    }

    #[test]
    #[ignore = "requires pnpm and the generated web formatter"]
    fn label_refresh_matches_full_generation_and_rejects_access_changes() {
        let project = crm();
        let root = project.path();
        let web =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../starters/b2b-crm-ticketing/app/web");
        fs::create_dir_all(root.join("app/web")).unwrap();
        for file in ["registry.ts", "AssignedTicketsPage.tsx", "setup.ts"] {
            fs::copy(web.join(file), root.join("app/web").join(file)).unwrap();
        }
        assert_eq!(
            crate::generation::run(root, false),
            std::process::ExitCode::SUCCESS
        );
        let path = root.join("spec/support.yaml");
        let source = fs::read_to_string(&path).unwrap();
        fs::write(
            &path,
            source.replace("Support Tickets", "Incoming requests"),
        )
        .unwrap();
        assert!(crate::generation::refresh_labels(root).unwrap());
        assert_eq!(
            crate::generation::run(root, true),
            std::process::ExitCode::SUCCESS
        );
        fs::write(
            path,
            source.replace(
                "access: { role: support_agent }",
                "access: { authenticated: true }",
            ),
        )
        .unwrap();
        assert!(!crate::generation::refresh_labels(root).unwrap());
    }

    #[test]
    fn hand_written_changes_invalidate_the_candidate() {
        let project = crm();
        let before = source_id(project.path()).unwrap();
        fs::create_dir_all(project.path().join("app/web")).unwrap();
        fs::write(project.path().join("app/web/setup.ts"), "export {};").unwrap();
        assert_ne!(source_id(project.path()).unwrap(), before);
    }

    #[test]
    fn detects_access_changes_without_ddl_and_rejects_stale_plans() {
        let base = crm();
        let candidate = crm();
        let path = candidate.path().join("spec/support.yaml");
        let source = fs::read_to_string(&path).unwrap();
        let (prefix, close) = source.split_once("        close:\n").unwrap();
        let close = close.replacen(
            "access: { role: support_agent }",
            "access: { authenticated: true }",
            1,
        );
        let broad = format!("{prefix}        close:\n{close}");
        fs::write(base.path().join("spec/support.yaml"), broad).unwrap();
        fs::write(
            &path,
            source.replace("delete: { role: admin }", "delete: { authenticated: true }"),
        )
        .unwrap();
        let result = run(candidate.path(), base.path(), None).unwrap();
        assert!(result["database"]["sql"].is_null());
        let permissions = result["permissions"].as_array().unwrap();
        assert!(
            permissions
                .iter()
                .any(|item| item["object"] == "Ticket.workflow.transitions.close"
                    && item["lost"].as_array().unwrap().contains(&json!("member")))
        );
        assert!(permissions.iter().any(|item| {
            item["object"] == "Ticket.access.delete"
                && item["gained"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("member"))
        }));
        assert!(!candidate.path().join("generated").exists());
        fs::write(&path, source).unwrap();
        let error = run(candidate.path(), base.path(), result["plan_id"].as_str()).unwrap_err();
        assert_eq!(error["error"], "stale_plan");
    }
}
