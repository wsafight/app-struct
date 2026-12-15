use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[test]
fn starter_migrations_enforce_every_declared_tenant_policy() {
    for (name, count) in [("ai-workbench", 3), ("b2b-crm-ticketing", 4)] {
        let starter = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../starters")
            .join(name);
        let temporary = tempfile::tempdir().unwrap();
        let root = temporary.path();
        for file in ["appstruct.yaml", "appstruct.lock"] {
            fs::copy(starter.join(file), root.join(file)).unwrap();
        }
        fs::create_dir(root.join("spec")).unwrap();
        for file in fs::read_dir(starter.join("spec")).unwrap() {
            let file = file.unwrap();
            fs::copy(file.path(), root.join("spec").join(file.file_name())).unwrap();
        }
        let output = Command::new(env!("CARGO_BIN_EXE_appstruct"))
            .current_dir(root)
            .env_remove("DATABASE_URL")
            .args(["migrate", "dev", "--accept"])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let snapshot = fs::read_to_string(root.join(".appstruct/schema.snapshot.json")).unwrap();
        let schema = appstruct_migrate::from_json(&snapshot).unwrap();
        let sql = fs::read_to_string(root.join("migrations/0001_appstruct.sql")).unwrap();
        assert_eq!(schema.rls_tables.len(), count);
        assert_eq!(
            schema.rls_tables.len(),
            sql.matches("CREATE POLICY").count()
        );
        for table in schema.rls_tables {
            assert!(sql.contains(&format!("ALTER TABLE \"{table}\" FORCE ROW LEVEL SECURITY")));
            assert!(sql.contains(&format!("CREATE POLICY \"rls_tenant_{table}\"")));
        }
    }
}

#[test]
fn saas_product_demo_preserves_the_starter_and_extends_its_modules() {
    let temporary = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_appstruct"))
        .current_dir(temporary.path())
        .args(["new", "saas-demo", "--template", "saas"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let expected = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/saas-demo");
    let starter = temporary.path().join("saas-demo");
    assert_starter_files_preserved(&starter, &expected, Path::new(""));
    let starter = appstruct_compiler::compile_project(&starter).unwrap();
    let product = appstruct_compiler::compile_project(&expected).unwrap();
    assert!(starter.auth.enabled && starter.tenant.enabled && starter.file.enabled);
    assert!(!starter.billing.enabled && !starter.report.enabled);
    assert!(product.auth.enabled && product.tenant.enabled && product.file.enabled);
    assert!(product.billing.enabled && product.report.enabled);
    assert_eq!(product.report.free_runs, Some(3));
    let extensions = fs::read_to_string(expected.join("app/backend/src/lib.rs")).unwrap();
    assert!(extensions.contains(".routes(approvals::router().merge(assistant::router()))"));
    assert!(extensions.contains(".job_handler(assistant::AiJobs::default())"));
    let proxy = fs::read_to_string(expected.join("deploy/nginx.conf")).unwrap();
    let streaming = proxy
        .split("location ~ ^/api/product/assistant/[^/]+/events$ {")
        .nth(1)
        .unwrap()
        .split('}')
        .next()
        .unwrap();
    for directive in [
        "proxy_pass http://$appstruct_api$request_uri;",
        "proxy_buffering off;",
        "proxy_cache off;",
        "proxy_read_timeout 65s;",
    ] {
        assert!(streaming.contains(directive));
    }
}

fn assert_starter_files_preserved(actual: &Path, expected: &Path, relative: &Path) {
    for name in entries(actual) {
        let relative_path = relative.join(&name);
        if matches!(
            relative_path.to_str(),
            Some(
                "appstruct.yaml"
                    | "README.md"
                    | ".env"
                    | ".env.example"
                    | ".gitignore"
                    | "app/backend/Cargo.toml"
                    | "app/backend/src/lib.rs"
                    | "deploy/nginx.conf"
            )
        ) {
            continue;
        }
        let actual_path = actual.join(&name);
        let expected_path = expected.join(name);
        if actual_path.is_dir() {
            assert!(expected_path.is_dir());
            assert_starter_files_preserved(&actual_path, &expected_path, &relative_path);
        } else {
            assert_eq!(
                fs::read(&actual_path).unwrap(),
                fs::read(&expected_path).unwrap(),
                "file bytes differ for {}",
                actual_path.display()
            );
        }
    }
}

fn entries(directory: &Path) -> Vec<PathBuf> {
    let mut entries = fs::read_dir(directory)
        .unwrap()
        .map(|entry| PathBuf::from(entry.unwrap().file_name()))
        .collect::<Vec<_>>();
    entries.sort();
    entries
}
