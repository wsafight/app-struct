use super::render;
use crate::{Artifact, ArtifactKind, CodegenError};
use appstruct_ir::AppIr;
use quote::quote;

mod disabled;
mod dispatch;
mod lease;
mod metrics;
mod schedule;
mod test_support;
mod timing;

use disabled::disabled_source;
use test_support::{test_worker_gate_source, test_worker_gate_wait};

pub(super) fn plan(ir: &AppIr) -> Result<Vec<Artifact>, CodegenError> {
    let source = if ir.jobs.enabled {
        enabled_source(ir)?
    } else {
        disabled_source()?
    };
    Ok(vec![Artifact::text(
        "backend/src/jobs.rs",
        source,
        ArtifactKind::RustSource,
    )])
}

fn enabled_source(ir: &AppIr) -> Result<String, CodegenError> {
    let contract = contract_source();
    let queues = queue_source(ir);
    let schedules = schedule::definitions(ir);
    let enqueue = enqueue_source();
    let worker = worker_source(ir.jobs.poll_interval_ms, ir.jobs.lease_seconds);
    let schedule_persistence = schedule::persistence();
    let persistence = persistence_source(ir.report.enabled);
    let mail = (ir.mail.enabled).then(mail_source);
    let dispatcher = dispatch::source(ir);
    render(quote! {
        use async_trait::async_trait;
        use sqlx::Row as _;
        use crate::database::{DatabaseExecutor, Database,  DbErr, Sql};
        use serde::Serialize;
        use std::{
            env, fmt,
            sync::Arc,
            time::Duration,
        };
        #contract
        #queues
        #schedules
        #enqueue
        #worker
        #schedule_persistence
        #persistence
        #mail
        #dispatcher
    })
}

fn contract_source() -> proc_macro2::TokenStream {
    quote! {
        #[derive(Clone, Debug)]
        pub struct Job {
            pub id: uuid::Uuid,
            pub queue: String,
            pub kind: String,
            pub payload: serde_json::Value,
            pub tenant_id: Option<uuid::Uuid>,
            pub attempts: i32,
            pub max_attempts: i32,
            pub backoff_seconds: i64,
        }
        #[derive(Clone, Debug, PartialEq, Eq)]
        pub struct JobReceipt { pub id: uuid::Uuid, pub deduplicated: bool }
        #[derive(Clone, Debug)]
        pub struct JobHandlerError(pub String);
        impl fmt::Display for JobHandlerError {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }
        impl std::error::Error for JobHandlerError {}
        #[derive(Debug)]
        pub enum JobError {
            Disabled, UnknownQueue(String), InvalidInput(String),
            Serialization(String), Database(DbErr), LeaseLost,
        }
        impl fmt::Display for JobError {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    Self::Disabled => formatter.write_str("jobs module is disabled"),
                    Self::UnknownQueue(name) => write!(formatter, "unknown job queue `{name}`"),
                    Self::InvalidInput(error) => write!(formatter, "invalid job input: {error}"),
                    Self::Serialization(error) => write!(formatter, "job serialization failed: {error}"),
                    Self::Database(error) => write!(formatter, "jobs database operation failed: {error}"),
                    Self::LeaseLost => formatter.write_str("job lease is no longer owned by this worker"),
                }
            }
        }
        impl std::error::Error for JobError {}
        impl From<DbErr> for JobError {
            fn from(error: DbErr) -> Self { Self::Database(error) }
        }
        #[async_trait]
        pub trait JobHandler: Send + Sync {
            async fn handle(&self, job: &Job) -> Result<(), JobHandlerError>;
        }
    }
}

fn queue_source(ir: &AppIr) -> proc_macro2::TokenStream {
    let queues = ir.jobs.queues.iter().map(|queue| {
        let name = &queue.name;
        let max_attempts = i32::try_from(queue.max_attempts).unwrap_or(100);
        let backoff_seconds = i64::try_from(queue.backoff_seconds).unwrap_or(3_600);
        quote! { #name => Some(QueueConfig { max_attempts: #max_attempts, backoff_seconds: #backoff_seconds }) }
    });
    quote! {
        #[derive(Clone, Copy)]
        struct QueueConfig { max_attempts: i32, backoff_seconds: i64 }
        fn queue_config(name: &str) -> Option<QueueConfig> {
            match name { #(#queues,)* _ => None }
        }
    }
}

fn enqueue_source() -> proc_macro2::TokenStream {
    quote! {
        pub(crate) async fn enqueue<C: DatabaseExecutor, T: Serialize>(
            database: &C, queue: &str, kind: &str, payload: &T,
            idempotency_key: Option<&str>,
            run_at: Option<chrono::DateTime<chrono::Utc>>,
            tenant_id: Option<uuid::Uuid>,
        ) -> Result<JobReceipt, JobError> {
            let config = queue_config(queue)
                .ok_or_else(|| JobError::UnknownQueue(queue.to_owned()))?;
            if kind.trim().is_empty() || kind.len() > 120 {
                return Err(JobError::InvalidInput(
                    "kind must contain between 1 and 120 bytes".to_owned()
                ));
            }
            if idempotency_key.is_some_and(|key| key.is_empty() || key.len() > 200) {
                return Err(JobError::InvalidInput(
                    "idempotency key must contain between 1 and 200 bytes".to_owned()
                ));
            }
            let payload = serde_json::to_value(payload)
                .map_err(|error| JobError::Serialization(error.to_string()))?;
            let id = uuid::Uuid::now_v7();
            let row = database.fetch_optional(Sql::bind("INSERT INTO \"_appstruct_jobs\" (id, queue, kind, payload, idempotency_key, tenant_id, status, attempts, max_attempts, backoff_seconds, run_at, created_at) VALUES ($1, $2, $3, $4, $5, $6, 'queued', 0, $7, $8, COALESCE($9, CURRENT_TIMESTAMP), CURRENT_TIMESTAMP) ON CONFLICT (idempotency_key) DO UPDATE SET idempotency_key = EXCLUDED.idempotency_key RETURNING id, (xmax <> 0) AS deduplicated",
                [
                    id.into(), queue.to_owned().into(), kind.to_owned().into(), payload.into(),
                    idempotency_key.map(str::to_owned).into(), tenant_id.into(),
                    config.max_attempts.into(), config.backoff_seconds.into(), run_at.into(),
                ],
            )).await?.ok_or_else(|| JobError::Database(DbErr::Protocol(
                "job enqueue returned no row".to_owned()
            )))?;
            Ok(JobReceipt {
                id: row.try_get("id")?, deduplicated: row.try_get("deduplicated")?,
            })
        }
    }
}

fn worker_source(poll_interval_ms: u64, lease_seconds: u64) -> proc_macro2::TokenStream {
    let (lease_seconds, max_idle_ms) = timing::worker_values(poll_interval_ms, lease_seconds);
    let gate_wait = test_worker_gate_wait(poll_interval_ms);
    let lifecycle = worker_lifecycle_source();
    let constructors = worker_constructors_source();
    let lease = lease::methods(lease_seconds);
    let run_once = metrics::run_once(lease_seconds);
    quote! {
        pub struct JobWorker {
            database: Database,
            handler: Arc<dyn JobHandler>,
            worker_id: String,
            kinds: Option<Vec<String>>,
        }
        impl JobWorker {
            #lease
            #constructors
            #run_once
            pub fn spawn(self) -> JobWorkerHandle {
                self.spawn_inner(None)
            }
            pub(crate) fn spawn_with_health(
                self, health: crate::ApplicationHealth,
            ) -> JobWorkerHandle {
                self.spawn_inner(Some(health))
            }
            fn spawn_inner(
                self, health: Option<crate::ApplicationHealth>,
            ) -> JobWorkerHandle {
                let concurrency = worker_concurrency("APPSTRUCT_JOB_CONCURRENCY");
                let mut workers = Vec::with_capacity(concurrency);
                for _ in 1..concurrency { workers.push(self.replica()); }
                workers.push(self);
                let observer = JobWorkerObserver { health };
                let task = appstruct_runtime::SupervisedTaskHandle::spawn(
                    "appstruct/jobs", observer, move |receiver| async move {
                        let mut registered = ensure_schedules(&workers[0].database).await.map_err(|error| {
                            tracing::error!(%error, "job schedule registration failed");
                        }).is_ok();
                        let mut tasks = tokio::task::JoinSet::new();
                        for (index, worker) in workers.into_iter().enumerate() {
                            let mut lane_receiver = receiver.clone();
                            tasks.spawn(async move {
                                let base_delay = Duration::from_millis(#poll_interval_ms);
                                let max_delay = Duration::from_millis(#max_idle_ms);
                                let mut idle_delay = base_delay;
                                let mut next_schedule_check = tokio::time::Instant::now();
                                loop {
                                    if *lane_receiver.borrow() { break; }
                                    #gate_wait
                                    if index == 0 && tokio::time::Instant::now() >= next_schedule_check {
                                        if !registered {
                                            registered = ensure_schedules(&worker.database).await.is_ok();
                                        }
                                        let delay = if registered {
                                            schedule_due(&worker.database, base_delay, max_delay).await.unwrap_or_else(|error| {
                                                tracing::error!(%error, "job schedule iteration failed");
                                                base_delay
                                            })
                                        } else { max_delay };
                                        next_schedule_check = tokio::time::Instant::now() + delay;
                                    }
                                    match worker.run_once().await {
                                        Ok(true) => {
                                            idle_delay = base_delay;
                                            continue;
                                        }
                                        Ok(false) => {}
                                        Err(error) => tracing::error!(%error, "job worker iteration failed"),
                                    }
                                    let sleep_for = if index == 0 && !SCHEDULES.is_empty() {
                                        idle_delay.min(next_schedule_check.saturating_duration_since(tokio::time::Instant::now()))
                                    } else { idle_delay };
                                    idle_delay = idle_delay.saturating_mul(2).min(max_delay);
                                    tokio::select! {
                                        () = tokio::time::sleep(sleep_for) => {}
                                        result = lane_receiver.changed() => if result.is_err() { break; }
                                    }
                            }
                        });
                    }
                    drop(receiver);
                    while let Some(result) = tasks.join_next().await {
                        result.map_err(appstruct_runtime::ShutdownError::new)?;
                    }
                    Ok(())
                });
                JobWorkerHandle { task }
            }
        }
        #lifecycle
    }
}

fn worker_constructors_source() -> proc_macro2::TokenStream {
    quote! {
        pub fn new(database: Database, handler: Arc<dyn JobHandler>) -> Self {
            Self {
                database, handler, worker_id: uuid::Uuid::now_v7().to_string(), kinds: None,
            }
        }
        pub fn for_kind(
            database: Database, handler: Arc<dyn JobHandler>, kind: &str,
        ) -> Self {
            Self::for_kinds(database, handler, &[kind])
        }
        pub fn for_kinds(
            database: Database, handler: Arc<dyn JobHandler>, kinds: &[&str],
        ) -> Self {
            Self {
                database, handler, worker_id: uuid::Uuid::now_v7().to_string(),
                kinds: Some(kinds.iter().map(|kind| (*kind).to_owned()).collect()),
            }
        }
        fn replica(&self) -> Self {
            Self {
                database: self.database.clone(), handler: Arc::clone(&self.handler),
                worker_id: uuid::Uuid::now_v7().to_string(), kinds: self.kinds.clone(),
            }
        }
    }
}

fn worker_lifecycle_source() -> proc_macro2::TokenStream {
    let test_gate = test_worker_gate_source();
    quote! {
        fn worker_concurrency(name: &str) -> usize {
            env::var(name).ok().and_then(|value| value.parse().ok())
                .filter(|value| (1..=64).contains(value)).unwrap_or(4)
        }
        #test_gate
        struct JobWorkerObserver {
            health: Option<crate::ApplicationHealth>,
        }
        impl appstruct_runtime::BackgroundTaskObserver for JobWorkerObserver {
            fn exited(&self, event: &appstruct_runtime::BackgroundTaskExit) {
                if let Some(health) = &self.health {
                    let detail = event.message.as_deref().unwrap_or("task completed");
                    health.mark_failed(format!("job worker exited unexpectedly: {detail}"));
                }
            }
        }
        pub struct JobWorkerHandle {
            task: appstruct_runtime::SupervisedTaskHandle,
        }
        impl JobWorkerHandle {
            pub async fn shutdown(self) -> Result<(), appstruct_runtime::ShutdownError> {
                self.task.shutdown().await
            }
        }
        #[async_trait]
        impl appstruct_runtime::ServiceHandle for JobWorkerHandle {
            fn service(&self) -> &'static str { "appstruct/jobs" }
            async fn shutdown(
                self: Box<Self>,
            ) -> Result<(), appstruct_runtime::ShutdownError> {
                JobWorkerHandle::shutdown(*self).await
            }
        }
    }
}

fn persistence_source(report: bool) -> proc_macro2::TokenStream {
    let terminal_report =
        report.then(|| quote! { || !crate::report::retryable_job_error(&job.kind, error) });
    quote! {
        async fn claim(
            database: &Database, worker_id: &str, lease_seconds: i64,
            kinds: Option<&[String]>,
        ) -> Result<Option<Job>, JobError> {
            let row = database.fetch_optional(Sql::bind("WITH candidate AS (SELECT id FROM \"_appstruct_jobs\" WHERE ((status = 'queued' AND run_at <= CURRENT_TIMESTAMP) OR (status = 'running' AND locked_until <= CURRENT_TIMESTAMP)) AND ($3::jsonb IS NULL OR kind IN (SELECT jsonb_array_elements_text($3))) ORDER BY run_at, id FOR UPDATE SKIP LOCKED LIMIT 1) UPDATE \"_appstruct_jobs\" AS job SET status = 'running', attempts = attempts + 1, locked_by = $1, locked_until = CURRENT_TIMESTAMP + ($2 * INTERVAL '1 second') FROM candidate WHERE job.id = candidate.id RETURNING job.id, job.queue, job.kind, job.payload, job.tenant_id, job.attempts, job.max_attempts, job.backoff_seconds",
                [
                    worker_id.to_owned().into(), lease_seconds.into(),
                    kinds.map(|kinds| serde_json::json!(kinds)).into(),
                ],
            )).await?;
            row.map(job_from_row).transpose().map_err(JobError::from)
        }
        fn job_from_row(row: crate::database::PgRow) -> Result<Job, DbErr> {
            Ok(Job {
                id: row.try_get("id")?, queue: row.try_get("queue")?,
                kind: row.try_get("kind")?, payload: row.try_get("payload")?,
                tenant_id: row.try_get("tenant_id")?, attempts: row.try_get("attempts")?,
                max_attempts: row.try_get("max_attempts")?,
                backoff_seconds: row.try_get("backoff_seconds")?,
            })
        }
        async fn complete(
            database: &Database, worker_id: &str, id: uuid::Uuid,
        ) -> Result<(), JobError> {
            let result = database.execute(Sql::bind("UPDATE \"_appstruct_jobs\" SET status = 'succeeded', completed_at = CURRENT_TIMESTAMP, locked_by = NULL, locked_until = NULL, last_error = NULL WHERE id = $1 AND status = 'running' AND locked_by = $2",
                [id.into(), worker_id.to_owned().into()],
            )).await?;
            if result.rows_affected() == 1 { Ok(()) } else { Err(JobError::LeaseLost) }
        }
        async fn fail(
            database: &Database, worker_id: &str, job: &Job, error: &str,
        ) -> Result<(), JobError> {
            let terminal = job.attempts >= job.max_attempts #terminal_report;
            let status = if terminal { "dead" } else { "queued" };
            let exponent = u32::try_from((job.attempts - 1).clamp(0, 30)).unwrap_or(0);
            let delay = job.backoff_seconds.saturating_mul(1_i64 << exponent).min(3_600);
            let error = error.chars().take(2_000).collect::<String>();
            let result = database.execute(Sql::bind("UPDATE \"_appstruct_jobs\" SET status = $3, last_error = $4, locked_by = NULL, locked_until = NULL, run_at = CASE WHEN $3 = 'queued' THEN CURRENT_TIMESTAMP + ($5 * INTERVAL '1 second') ELSE run_at END, completed_at = CASE WHEN $3 = 'dead' THEN CURRENT_TIMESTAMP ELSE NULL END WHERE id = $1 AND status = 'running' AND locked_by = $2",
                [
                    job.id.into(), worker_id.to_owned().into(), status.to_owned().into(),
                    error.into(), delay.into(),
                ],
            )).await?;
            if result.rows_affected() == 1 { Ok(()) } else { Err(JobError::LeaseLost) }
        }
    }
}

fn mail_source() -> proc_macro2::TokenStream {
    quote! {
        #[derive(Clone, Debug, Serialize, serde::Deserialize)]
        pub struct MailJobPayload {
            pub template: String,
            pub recipient: String,
            pub variables: std::collections::BTreeMap<String, String>,
        }

        pub struct MailJobHandler { mail: crate::MailState }

        impl MailJobHandler {
            pub fn new(mail: crate::MailState) -> Self { Self { mail } }
        }

        #[async_trait]
        impl JobHandler for MailJobHandler {
            async fn handle(&self, job: &Job) -> Result<(), JobHandlerError> {
                if job.kind != "mail.send" {
                    return Err(JobHandlerError(format!(
                        "mail handler does not support job kind `{}`", job.kind
                    )));
                }
                let payload: MailJobPayload = serde_json::from_value(job.payload.clone())
                    .map_err(|error| JobHandlerError(error.to_string()))?;
                self.mail.send_template(
                    &payload.template, &payload.recipient, &payload.variables, job.tenant_id,
                ).await.map(|_| ()).map_err(|error| JobHandlerError(error.to_string()))
            }
        }
    }
}
