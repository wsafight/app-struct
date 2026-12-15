use crate::report;
use postgres::{Client, IsolationLevel};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, clap::Args)]
pub(crate) struct Options {
    #[arg(long, required_unless_present = "open", conflicts_with = "open")]
    table: Option<String>,
    #[arg(
        long = "column",
        required_unless_present = "open",
        conflicts_with = "open"
    )]
    columns: Vec<String>,
    #[arg(long, conflicts_with = "open", default_value = "public")]
    schema: String,
    #[arg(long)]
    open: Option<PathBuf>,
    #[arg(long, conflicts_with = "open")]
    save: Option<PathBuf>,
    #[arg(long,default_value_t=1,value_parser=clap::value_parser!(i64).range(1..=10000))]
    page: i64,
    #[arg(long,default_value_t=25,value_parser=clap::value_parser!(i64).range(1..=100))]
    page_size: i64,
    #[arg(long)]
    show_rows: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct View {
    schema: String,
    table: String,
    columns: Vec<String>,
}

fn identifier(name: &str) -> Result<String, String> {
    if name.is_empty() || name.len() > 63 || name.chars().any(char::is_control) {
        return Err("invalid PostgreSQL identifier".into());
    }
    Ok(format!("\"{}\"", name.replace('"', "\"\"")))
}

fn preview(
    client: &mut Client,
    view: &View,
    page: i64,
    size: i64,
    rows: bool,
) -> Result<Value, String> {
    let table = format!("{}.{}", identifier(&view.schema)?, identifier(&view.table)?);
    let columns = view
        .columns
        .iter()
        .map(|name| identifier(name))
        .collect::<Result<Vec<_>, _>>()?;
    let unique = columns.iter().collect::<std::collections::BTreeSet<_>>();
    if columns.is_empty() || columns.len() != unique.len() {
        return Err("select distinct columns".into());
    }
    let mut transaction = client
        .build_transaction()
        .isolation_level(IsolationLevel::RepeatableRead)
        .read_only(true)
        .start()
        .map_err(|_| "cannot start read-only snapshot")?;
    transaction
        .batch_execute("SET LOCAL search_path = pg_catalog; SET LOCAL statement_timeout = '8s'")
        .map_err(|_| "cannot secure preview session")?;
    let metadata = transaction
        .query_opt(
            "SELECT c.oid, has_table_privilege(c.oid,'INSERT,UPDATE,DELETE,TRUNCATE')
            OR has_any_column_privilege(c.oid,'INSERT,UPDATE'),
            ARRAY(SELECT a.attname::text FROM pg_constraint con
                  CROSS JOIN LATERAL unnest(con.conkey) WITH ORDINALITY AS k(num,ord)
                  JOIN pg_attribute a ON a.attrelid=con.conrelid AND a.attnum=k.num
                  WHERE con.conrelid=c.oid AND con.contype='p' ORDER BY k.ord)
         FROM pg_class c JOIN pg_namespace n ON c.relnamespace=n.oid
         WHERE n.nspname=$1 AND c.relname=$2 AND c.relkind IN ('r','p')
           AND has_schema_privilege(n.oid,'USAGE')",
            &[&view.schema, &view.table],
        )
        .map_err(|_| "cannot inspect table")?
        .ok_or("unknown or inaccessible table")?;
    if metadata.get::<_, bool>(1) {
        return Err("use a dedicated account without write privileges".into());
    }
    let oid: u32 = metadata.get(0);
    let keys: Vec<String> = metadata.get(2);
    let visible = transaction
        .query(
            "SELECT attname::text FROM pg_attribute WHERE attrelid=$1 AND attnum>0
         AND NOT attisdropped AND has_column_privilege(attrelid,attnum,'SELECT')",
            &[&oid],
        )
        .map_err(|_| "cannot inspect column privileges")?
        .into_iter()
        .map(|row| row.get::<_, String>(0))
        .collect::<Vec<_>>();
    if !view.columns.iter().all(|name| visible.contains(name)) {
        return Err("a selected column is missing or inaccessible; review this view".into());
    }
    let stable = !keys.is_empty() && keys.iter().all(|key| visible.contains(key));
    let mut result = json!({"view":view,"can_browse":stable,"stable_order":stable,"can_write":false,"migration_management":false});
    if !rows {
        return Ok(result);
    }
    if !stable {
        return Err("no readable primary key; paged row preview unavailable".into());
    }
    let order = keys
        .iter()
        .map(|name| identifier(name))
        .collect::<Result<Vec<_>, _>>()?
        .join(", ");
    let select = columns.join(", ");
    let total: i64 = transaction
        .query_one(&format!("SELECT count(*) FROM {table}"), &[])
        .map_err(|_| "count failed; check SELECT privileges")?
        .get(0);
    let page = page.min(((total - 1) / size + 1).max(1));
    let records = transaction
        .query(
            &format!(
                "SELECT row_to_json(visible)::text FROM
                  (SELECT {select} FROM {table} ORDER BY {order} LIMIT $1 OFFSET $2) AS visible"
            ),
            &[&size, &((page - 1) * size)],
        )
        .map_err(|_| "row preview failed")?;
    result["rows"] = Value::Array(
        records
            .iter()
            .map(|row| serde_json::from_str(row.get::<_, &str>(0)))
            .collect::<Result<Vec<Value>, _>>()
            .map_err(|_| "invalid row JSON")?,
    );
    result["meta"] =
        json!({"page":page,"page_size":size,"total":total,"total_pages":(total+size-1)/size});
    Ok(result)
}

fn execute(options: &Options, project: Option<&Path>) -> Result<Value, String> {
    let cwd = std::env::current_dir().map_err(|_| "unknown working directory")?;
    if project.is_some() || appstruct_compiler::discover_project(&cwd).is_ok() {
        return Err("raw preview cannot evaluate application policies; use the generated application inside a project".into());
    }
    let view = if let Some(path) = &options.open {
        serde_json::from_slice(&std::fs::read(path).map_err(|_| "cannot read view")?)
            .map_err(|_| "invalid preview view")?
    } else {
        View {
            schema: options.schema.clone(),
            table: options.table.clone().ok_or("missing table")?,
            columns: options.columns.clone(),
        }
    };
    if options.show_rows {
        if report::is_json() || !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err("row preview requires a local interactive terminal".into());
        }
        print!("Display selected rows from {}? [yes/no] ", json!(view));
        io::stdout().flush().map_err(|_| "terminal unavailable")?;
        let mut answer = String::new();
        io::stdin()
            .read_line(&mut answer)
            .map_err(|_| "confirmation failed")?;
        if answer.trim() != "yes" {
            return Err("preview cancelled".into());
        }
    }
    let url = std::env::var("APPSTRUCT_PREVIEW_URL")
        .map_err(|_| "set APPSTRUCT_PREVIEW_URL for the read-only account")?;
    let mut client = appstruct_migrate::connect_database(&url)
        .map_err(|_| "cannot connect to preview database")?;
    let result = preview(
        &mut client,
        &view,
        options.page,
        options.page_size,
        options.show_rows,
    )?;
    if let Some(path) = &options.save {
        let bytes = serde_json::to_vec_pretty(&view).map_err(|_| "cannot serialize view")?;
        crate::transaction::write_new(path, &bytes)
            .map_err(|error| format!("cannot save view: {error}"))?;
    }
    Ok(result)
}

pub(crate) fn run(options: &Options, project: Option<&Path>) -> ExitCode {
    match execute(options, project) {
        Ok(result) => {
            report::success(&result);
            ExitCode::SUCCESS
        }
        Err(message) => report::fail(
            "AS6315",
            report::ErrorCategory::Database,
            message,
            report::ExitClass::Database,
        ),
    }
}
