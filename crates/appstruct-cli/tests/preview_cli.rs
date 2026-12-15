use std::process::Command;

#[test]
fn preview_does_not_send_business_data_to_pipes() {
    let directory = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_appstruct"))
        .current_dir(directory.path())
        .args([
            "preview",
            "--table",
            "accounts",
            "--column",
            "id",
            "--show-rows",
        ])
        .env_remove("APPSTRUCT_PREVIEW_URL")
        .output()
        .unwrap();
    assert!(String::from_utf8_lossy(&output.stderr).contains("interactive terminal"));
}

#[test]
fn preview_refuses_table_owner() {
    let Ok(url) = std::env::var("APPSTRUCT_E2E_DATABASE_URL") else {
        return;
    };
    let mut client = appstruct_migrate::connect_database(&url).unwrap();
    let name = format!("preview_{}", std::process::id());
    let directory = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_appstruct"))
            .current_dir(directory.path())
            .arg("preview")
            .args(args)
            .env("APPSTRUCT_PREVIEW_URL", &url)
            .output()
            .unwrap()
    };
    client
        .batch_execute(&format!(
            "CREATE SCHEMA {name}; CREATE TABLE {name}.items(id int PRIMARY KEY, name text);"
        ))
        .unwrap();
    let save = [
        "--schema",
        &name,
        "--table",
        "items",
        "--column",
        "name",
        "--save",
        "view.json",
    ];
    let owner = run(&save);
    client
        .batch_execute(&format!("DROP SCHEMA {name} CASCADE"))
        .unwrap();
    assert!(String::from_utf8_lossy(&owner.stderr).contains("without write privileges"));
    assert!(!directory.path().join("view.json").exists());
}

#[test]
fn preview_rechecks_columns_and_never_overwrites_views() {
    let (Ok(url), Ok(reader)) = (
        std::env::var("APPSTRUCT_E2E_DATABASE_URL"),
        std::env::var("APPSTRUCT_E2E_PREVIEW_URL"),
    ) else {
        return;
    };
    let mut client = appstruct_migrate::connect_database(&url).unwrap();
    let mut viewer = appstruct_migrate::connect_database(&reader).unwrap();
    let role: String = viewer
        .query_one("SELECT quote_ident(current_user)", &[])
        .unwrap()
        .get(0);
    let name = format!("preview_read_{}", std::process::id());
    let directory = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_appstruct"))
            .current_dir(directory.path())
            .arg("preview")
            .args(args)
            .env("APPSTRUCT_PREVIEW_URL", &reader)
            .output()
            .unwrap()
    };
    client.batch_execute(&format!("CREATE SCHEMA {name}; CREATE TABLE {name}.items(id int PRIMARY KEY, name text, secret text);
        GRANT USAGE ON SCHEMA {name} TO {role}; GRANT SELECT(id, name) ON {name}.items TO {role};")).unwrap();
    let save = [
        "--schema",
        &name,
        "--table",
        "items",
        "--column",
        "name",
        "--save",
        "view.json",
    ];
    let open = ["--open", "view.json"];
    let first = run(&save);
    let duplicate = run(&save);
    let reopened = run(&open);
    client
        .batch_execute(&format!("REVOKE SELECT(name) ON {name}.items FROM {role}"))
        .unwrap();
    let revoked = run(&open);
    client
        .batch_execute(&format!("ALTER TABLE {name}.items DROP COLUMN name"))
        .unwrap();
    let missing = run(&open);
    client
        .batch_execute(&format!("DROP SCHEMA {name} CASCADE"))
        .unwrap();
    assert!(first.status.success(), "{first:?}");
    assert!(!duplicate.status.success());
    assert!(reopened.status.success());
    assert!(!revoked.status.success());
    assert!(!missing.status.success());
    let view: serde_json::Value =
        serde_json::from_slice(&std::fs::read(directory.path().join("view.json")).unwrap())
            .unwrap();
    assert_eq!(
        view,
        serde_json::json!({"schema":name,"table":"items","columns":["name"]})
    );
}
