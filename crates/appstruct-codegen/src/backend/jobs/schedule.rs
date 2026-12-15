use appstruct_ir::AppIr;
use proc_macro2::TokenStream;
use quote::quote;

pub(super) fn definitions(ir: &AppIr) -> TokenStream {
    let schedules = ir.jobs.schedules.iter().map(|schedule| {
        let name = &schedule.name;
        let cron = &schedule.cron;
        let interval = schedule.interval_seconds.map_or_else(
            || quote! { None },
            |seconds| {
                let seconds = i64::try_from(seconds).unwrap_or(86_400);
                quote! { Some(#seconds) }
            },
        );
        let queue = &schedule.queue;
        let kind = &schedule.kind;
        let payload = &schedule.payload;
        quote! {
            ScheduleConfig {
                name: #name, cron: #cron, interval_seconds: #interval,
                queue: #queue, kind: #kind, payload: #payload,
            }
        }
    });
    let report_schedule = ir.report.enabled.then(|| {
        let queue = &ir.report.queue;
        quote! {
            ScheduleConfig {
                name: "_appstruct_report_retention", cron: "@every 24h",
                interval_seconds: Some(86_400), queue: #queue,
                kind: "report.cleanup", payload: "{}",
            }
        }
    });
    quote! {
        #[derive(Clone, Copy)]
        struct ScheduleConfig {
            name: &'static str,
            cron: &'static str,
            interval_seconds: Option<i64>,
            queue: &'static str,
            kind: &'static str,
            payload: &'static str,
        }
        fn schedule_configs() -> &'static [ScheduleConfig] {
            &[#(#schedules,)* #report_schedule]
        }
        static SCHEDULES: std::sync::LazyLock<std::collections::BTreeMap<&str, &ScheduleConfig>> =
            std::sync::LazyLock::new(|| schedule_configs().iter().map(|config| (config.name, config)).collect());
        static CALENDARS: std::sync::LazyLock<std::collections::BTreeMap<&str, Result<cron::Schedule, String>>> =
            std::sync::LazyLock::new(|| schedule_configs().iter()
                .filter(|config| config.interval_seconds.is_none())
                .map(|config| {
                    let parsed = format!("0 {} *", config.cron).parse::<cron::Schedule>()
                        .map_err(|error| format!("invalid schedule `{}`: {error}", config.name));
                    (config.name, parsed)
                }).collect());
        static SCHEDULE_NAMES: std::sync::LazyLock<serde_json::Value> =
            std::sync::LazyLock::new(|| serde_json::json!(SCHEDULES.keys().collect::<Vec<_>>()));
    }
}

pub(super) fn persistence() -> TokenStream {
    quote! {
        fn next_schedule_run(
            schedule: &ScheduleConfig,
            now: chrono::DateTime<chrono::Utc>,
        ) -> Result<chrono::DateTime<chrono::Utc>, JobError> {
            if let Some(seconds) = schedule.interval_seconds {
                return Ok(now + chrono::Duration::seconds(seconds));
            }
            let parsed = CALENDARS[schedule.name].as_ref()
                .map_err(|error| JobError::InvalidInput(error.clone()))?;
            parsed.after(&now).next().ok_or_else(|| JobError::InvalidInput(format!(
                "schedule `{}` has no future occurrence", schedule.name
            )))
        }

        async fn ensure_schedules(database: &Database) -> Result<(), JobError> {
            let transaction = database.begin().await?;
            let clock = transaction.fetch_optional(Sql::new("SELECT CURRENT_TIMESTAMP AS scheduler_now".to_owned(),
            )).await?.ok_or_else(|| JobError::Database(DbErr::Protocol(
                "database clock query returned no row".to_owned()
            )))?;
            let now: chrono::DateTime<chrono::Utc> = clock.try_get("scheduler_now")?;
            for schedule in schedule_configs() {
                let next_run_at = if schedule.interval_seconds.is_some() {
                    now
                } else {
                    next_schedule_run(schedule, now)?
                };
                transaction.execute(Sql::bind(
                    "INSERT INTO \"_appstruct_job_schedules\" AS schedule (id, name, cron, interval_seconds, queue, kind, payload, enabled, paused, next_run_at, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, TRUE, FALSE, $8, CURRENT_TIMESTAMP) ON CONFLICT (name) DO UPDATE SET cron = EXCLUDED.cron, interval_seconds = EXCLUDED.interval_seconds, queue = EXCLUDED.queue, kind = EXCLUDED.kind, payload = EXCLUDED.payload, enabled = TRUE, next_run_at = CASE WHEN schedule.enabled AND schedule.cron = EXCLUDED.cron AND schedule.interval_seconds IS NOT DISTINCT FROM EXCLUDED.interval_seconds THEN schedule.next_run_at ELSE EXCLUDED.next_run_at END",
                    [
                        uuid::Uuid::now_v7().into(), schedule.name.to_owned().into(),
                        schedule.cron.to_owned().into(), schedule.interval_seconds.into(),
                        schedule.queue.to_owned().into(), schedule.kind.to_owned().into(),
                        serde_json::from_str::<serde_json::Value>(schedule.payload)
                            .map_err(|error| JobError::Serialization(error.to_string()))?.into(),
                        next_run_at.into(),
                    ],
                )).await?;
            }
            transaction.execute(Sql::bind(
                "UPDATE \"_appstruct_job_schedules\" SET enabled = FALSE WHERE enabled AND name NOT IN (SELECT jsonb_array_elements_text($1))",
                [SCHEDULE_NAMES.clone().into()],
            )).await?;
            transaction.commit().await?;
            Ok(())
        }

        async fn schedule_due(database: &Database, base_delay: Duration, max_delay: Duration) -> Result<Duration, JobError> {
            if SCHEDULES.is_empty() { return Ok(max_delay); }
            let transaction = database.begin().await?;
            let rows = transaction.fetch_all(Sql::bind(
                "SELECT id, name, next_run_at, CURRENT_TIMESTAMP AS scheduler_now FROM \"_appstruct_job_schedules\" WHERE enabled AND NOT paused AND next_run_at <= CURRENT_TIMESTAMP AND name IN (SELECT jsonb_array_elements_text($1)) ORDER BY next_run_at, id LIMIT 32 FOR UPDATE SKIP LOCKED",
                [SCHEDULE_NAMES.clone().into()],
            )).await?;
            for row in rows {
                let name: &str = row.try_get("name")?;
                let schedule = SCHEDULES[name];
                let schedule_id: uuid::Uuid = row.try_get("id")?;
                let run_at: chrono::DateTime<chrono::Utc> = row.try_get("next_run_at")?;
                let scheduler_now: chrono::DateTime<chrono::Utc> =
                    row.try_get("scheduler_now")?;
                let next_run_at = next_schedule_run(schedule, scheduler_now)?;
                transaction.execute(Sql::bind(
                    "UPDATE \"_appstruct_job_schedules\" SET next_run_at = $2, last_run_at = CURRENT_TIMESTAMP WHERE id = $1",
                    [schedule_id.into(), next_run_at.into()],
                )).await?;
                let idempotency = format!("schedule:{}:{}", schedule.name, run_at.timestamp());
                enqueue(
                    &transaction, schedule.queue, schedule.kind,
                    &serde_json::from_str::<serde_json::Value>(schedule.payload)
                        .map_err(|error| JobError::Serialization(error.to_string()))?,
                    Some(&idempotency), Some(run_at), None,
                ).await?;
            }
            let next = transaction.fetch_optional(Sql::bind(
                "SELECT next_run_at, clock_timestamp() AS scheduler_now FROM \"_appstruct_job_schedules\" WHERE enabled AND NOT paused AND name IN (SELECT jsonb_array_elements_text($1)) ORDER BY next_run_at LIMIT 1",
                [SCHEDULE_NAMES.clone().into()],
            )).await?;
            transaction.commit().await?;
            let Some(next) = next else { return Ok(max_delay) };
            let now: chrono::DateTime<chrono::Utc> = next.try_get("scheduler_now")?;
            let due: chrono::DateTime<chrono::Utc> = next.try_get("next_run_at")?;
            Ok((due - now).to_std().unwrap_or_default().clamp(base_delay, max_delay))
        }
    }
}
