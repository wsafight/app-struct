use super::manifest::{invalid, verify_manifest};
use crate::agent::plan;
use clap::{Args, ValueEnum};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};
use std::{fs, io};

#[derive(Debug, Args)]
pub(crate) struct Candidate {
    #[arg(long)]
    baseline: PathBuf,
    #[arg(long)]
    evidence: PathBuf,
    #[arg(long)]
    environment: String,
}

#[derive(Debug, Args)]
pub(crate) struct Approval {
    #[command(flatten)]
    candidate: Candidate,
    #[arg(long)]
    review_id: String,
    #[arg(long)]
    actor: String,
    #[arg(long)]
    action: Action,
}

#[derive(Debug, Args)]
pub(crate) struct Record {
    #[command(flatten)]
    candidate: Candidate,
    #[arg(long)]
    approval_id: String,
    #[arg(long)]
    actor: String,
    #[arg(long)]
    action: Action,
    #[arg(long)]
    outcome: Outcome,
}

#[derive(Debug, Clone, Copy, ValueEnum, Serialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Migration,
    Application,
}

#[derive(Debug, Clone, Copy, ValueEnum, Serialize)]
#[serde(rename_all = "snake_case")]
enum Outcome {
    Succeeded,
    Failed,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Evidence {
    source_id: String,
    plan_id: String,
    build_id: String,
    checks: Vec<Check>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Check {
    name: String,
    status: String,
    expected: String,
    actual: String,
    rerun: String,
}

pub(super) fn run(result: io::Result<Value>) -> ExitCode {
    match result {
        Ok(value) => crate::agent::output(Ok(value)),
        Err(error) => crate::report::fail(
            "AS6503",
            crate::report::ErrorCategory::Build,
            format!("release review rejected: {error}"),
            crate::report::ExitClass::Validation,
        ),
    }
}

pub(super) fn digest(value: &impl Serialize) -> String {
    hex::encode(Sha256::digest(
        serde_json::to_vec(value).expect("release JSON"),
    ))
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> io::Result<T> {
    serde_json::from_slice(&fs::read(path)?).map_err(|error| invalid(error.to_string()))
}

fn validate_checks(project: &Path, plan: &Value, checks: &[Check]) -> io::Result<()> {
    let mut required: BTreeSet<String> =
        serde_json::from_value(plan["verify"].clone()).map_err(io::Error::other)?;
    required.insert("migration_rehearsal".into());
    required.insert("runtime_policy".into());
    let ir =
        appstruct_compiler::compile_project(project).map_err(|_| invalid("invalid project"))?;
    if ir.tenant.rls {
        required.insert("rls".into());
    }
    let additional = project.join("scenarios/required.json");
    if additional.try_exists()? {
        required.extend(read::<Vec<String>>(&additional)?);
    }
    let mut seen = BTreeSet::new();
    for check in checks {
        if check.status != "passed"
            || [&check.name, &check.expected, &check.actual, &check.rerun]
                .iter()
                .any(|value| value.trim().is_empty())
            || !seen.insert(&check.name)
        {
            return Err(invalid(format!(
                "incomplete, duplicate or unsuccessful check: {}",
                check.name
            )));
        }
        required.remove(&check.name);
    }
    if !required.is_empty() {
        return Err(invalid(format!("missing runtime evidence: {required:?}")));
    }
    Ok(())
}

pub(super) fn inspect(project: &Path, candidate: &Candidate) -> io::Result<Value> {
    if candidate.environment.trim().is_empty() {
        return Err(invalid("target environment is required"));
    }
    let evidence: Evidence = read(&candidate.evidence)?;
    let plan = plan::run(project, &candidate.baseline, Some(&evidence.plan_id))
        .map_err(|error| invalid(error.to_string()))?;
    if plan["database"]["blocked"] != false {
        return Err(invalid("blocked migration plan"));
    }
    validate_checks(project, &plan, &evidence.checks)?;
    let manifest = verify_manifest(project)?;
    if manifest.source_id != evidence.source_id
        || plan["source_id"] != manifest.source_id
        || digest(&manifest) != evidence.build_id
        || plan::source_id(project).as_deref() != Ok(manifest.source_id.as_str())
    {
        return Err(invalid("source, execution evidence and build must match"));
    }
    let review = json!({"environment":candidate.environment, "plan":plan,
        "manifest":manifest, "evidence":evidence});
    Ok(json!({"review_id":digest(&review), "review":review, "ready_for_approval":true}))
}

fn timestamp(actor: &str) -> io::Result<String> {
    if actor.trim().is_empty() {
        return Err(invalid("actor is required"));
    }
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos()
        .to_string())
}

fn archive(project: &Path, key: &str, data: &Value) -> io::Result<()> {
    let root = project.join(".appstruct/releases");
    fs::create_dir_all(&root)?;
    crate::transaction::write_new(
        &root.join(format!("{key}.json")),
        &serde_json::to_vec_pretty(data).map_err(io::Error::other)?,
    )
}

pub(super) fn approve(project: &Path, args: &Approval) -> io::Result<Value> {
    let review = inspect(project, &args.candidate)?;
    if args.review_id != review["review_id"] {
        return Err(invalid("review has changed; inspect the new candidate"));
    }
    let approval = json!({"review":review, "actor":args.actor,
        "action":args.action, "approved_at_ns":timestamp(&args.actor)?});
    let approval_id = digest(&approval);
    archive(project, &approval_id, &approval)?;
    Ok(json!({"approval_id":approval_id,"review_id":args.review_id,
        "environment":args.candidate.environment,"action":args.action,"actor":args.actor}))
}

pub(super) fn record(project: &Path, args: &Record) -> io::Result<Value> {
    let key = &args.approval_id;
    if key.len() != 64 || !key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(invalid("invalid approval identifier"));
    }
    let approval: Value = read(&project.join(format!(".appstruct/releases/{key}.json")))?;
    if digest(&approval) != *key
        || approval["action"] != json!(args.action)
        || approval["review"] != inspect(project, &args.candidate)?
    {
        return Err(invalid(
            "approval does not match action, environment or current release",
        ));
    }
    let record = json!({"approval_id":key,"actor":args.actor, "action":args.action,
        "environment":args.candidate.environment,"outcome":args.outcome,
        "recorded_at_ns":timestamp(&args.actor)?});
    archive(project, &format!("{key}.result"), &record)?;
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(root: &Path) -> Approval {
        let baseline =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/m0-project");
        fs::create_dir_all(root.join("spec")).unwrap();
        for file in ["appstruct.yaml", "spec/project.yaml", "spec/identity.yaml"] {
            fs::copy(baseline.join(file), root.join(file)).unwrap();
        }
        fs::create_dir_all(root.join("generated/web/dist")).unwrap();
        for path in [
            "backend",
            "generated/.appstruct-manifest.json",
            "generated/web/dist/index.html",
        ] {
            fs::write(root.join(path), "test").unwrap();
        }
        fs::write(
            root.join("appstruct.lock"),
            appstruct_compiler::project_lock("blank", None).unwrap(),
        )
        .unwrap();
        let plan = plan::run(root, &baseline, None).unwrap();
        super::super::write_manifest(
            root,
            Path::new("backend"),
            plan["source_id"].as_str().unwrap(),
        )
        .unwrap();
        let manifest = verify_manifest(root).unwrap();
        let evidence = root.join("evidence.json");
        let mut names: Vec<String> = serde_json::from_value(plan["verify"].clone()).unwrap();
        names.extend(["migration_rehearsal".into(), "runtime_policy".into()]);
        let checks = names
            .iter()
            .map(|name| {
                json!({"name":name,"expected":"403","actual":"403",
            "status":"passed","rerun":"run suite"})
            })
            .collect::<Vec<_>>();
        let report = json!({"source_id":manifest.source_id,"plan_id":plan["plan_id"],
            "checks":checks,"build_id":digest(&manifest)});
        fs::write(&evidence, serde_json::to_vec(&report).unwrap()).unwrap();
        let candidate = Candidate {
            baseline,
            evidence,
            environment: "staging".into(),
        };
        let review = inspect(root, &candidate).unwrap();
        assert!(!root.join(".appstruct/releases").exists());
        Approval {
            candidate,
            review_id: review["review_id"].as_str().unwrap().into(),
            actor: "reviewer".into(),
            action: Action::Migration,
        }
    }

    #[test]
    fn reviews_reject_missing_skipped_or_failed_evidence() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let args = release(root);
        let mut report: Evidence = read(&args.candidate.evidence).unwrap();
        let plan = plan::run(root, &args.candidate.baseline, None).unwrap();
        report.checks.last_mut().unwrap().status = "not_run".into();
        assert!(validate_checks(root, &plan, &report.checks).is_err());
        report.checks.pop();
        assert!(validate_checks(root, &plan, &report.checks).is_err());
        report.checks.last_mut().unwrap().status = "failed".into();
        assert!(
            validate_checks(root, &plan, &report.checks)
                .unwrap_err()
                .to_string()
                .contains("migration_rehearsal")
        );
    }

    #[test]
    fn approvals_are_single_use_and_bound_to_environment_action_source_and_artifacts() {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let args = release(root);
        let approval = approve(root, &args).unwrap();
        let mut operation = Record {
            candidate: args.candidate,
            approval_id: approval["approval_id"].as_str().unwrap().into(),
            action: Action::Application,
            actor: "operator".into(),
            outcome: Outcome::Succeeded,
        };
        assert!(record(root, &operation).is_err());
        operation.action = Action::Migration;
        operation.candidate.environment = "production".into();
        assert!(record(root, &operation).is_err());
        operation.candidate.environment = "staging".into();
        fs::write(root.join("backend"), "replaced").unwrap();
        assert!(record(root, &operation).is_err());
        fs::write(root.join("backend"), "test").unwrap();
        let path = root.join("spec/project.yaml");
        let spec = fs::read_to_string(&path).unwrap();
        fs::write(&path, spec.replace("role: admin", "role: member")).unwrap();
        assert!(record(root, &operation).is_err());
        fs::write(path, spec).unwrap();
        assert_eq!(record(root, &operation).unwrap()["actor"], "operator");
        assert!(record(root, &operation).is_err());
    }
}
