use appstruct_generated_backend::{
    ApiError, AppExtensions, Job, JobHandler, JobHandlerError, RequestContext,
    api::ticket::WorkflowTransitionInput,
    database::{Database, DatabaseExecutor, Sql},
    entities::ticket::Model,
    extensions::TicketHooks,
};
use async_trait::async_trait;
use tokio::sync::OnceCell;
use uuid::Uuid;

pub fn extensions() -> AppExtensions {
    AppExtensions::builder()
        .ticket_hooks(Approval)
        .job_handler(Notifications::default())
        .build()
}

struct Approval;

#[async_trait]
impl TicketHooks for Approval {
    async fn after_transition(
        &self,
        context: &RequestContext,
        transition: &str,
        _before: &Model,
        _input: &WorkflowTransitionInput,
        after: &Model,
    ) -> Result<(), ApiError> {
        if transition != "approve_escalation" {
            return Ok(());
        }
        let tenant = context.require_tenant()?;
        let approver = context.actor().ok_or(ApiError::Unauthorized)?.id;
        let reason = after.escalation_reason.clone().ok_or(ApiError::Internal)?;
        context
            .execute(Sql::bind(
                "INSERT INTO escalations (id,tenant_id,ticket_id,reason,approved_by,delivery)
             VALUES ($1,$2,$1,$3,$4,'queued')",
                [
                    after.id.into(),
                    tenant.into(),
                    reason.into(),
                    approver.into(),
                ],
            ))
            .await?;
        context
            .enqueue_job(
                "default",
                "support.notify_approval",
                &serde_json::json!({"ticket":after.id}),
                Some(&format!("approval:{tenant}:{}", after.id)),
                None,
            )
            .await
            .map_err(|_| ApiError::Internal)?;
        Ok(())
    }
}

#[derive(Default)]
struct Notifications {
    database: OnceCell<Database>,
}

#[async_trait]
impl JobHandler for Notifications {
    async fn handle(&self, job: &Job) -> Result<(), JobHandlerError> {
        if job.kind != "support.notify_approval" {
            return Err(JobHandlerError("unknown notification kind".into()));
        }
        let tenant = job
            .tenant_id
            .ok_or_else(|| JobHandlerError("missing tenant".into()))?;
        let ticket: Uuid = serde_json::from_value(job.payload["ticket"].clone())
            .map_err(|_| JobHandlerError("invalid ticket".into()))?;
        let database = self
            .database
            .get_or_try_init(|| async {
                let url = std::env::var("DATABASE_URL")
                    .map_err(|_| JobHandlerError("database not configured".into()))?;
                Database::connect(url)
                    .await
                    .map_err(|_| JobHandlerError("database unavailable".into()))
            })
            .await?;
        deliver(database, tenant, ticket)
            .await
            .map_err(|_| JobHandlerError("approval delivery failed".into()))
    }
}

async fn deliver(database: &Database, tenant: Uuid, ticket: Uuid) -> Result<(), ApiError> {
    let transaction = database.begin_for_tenant(Some(tenant)).await?;
    let event_key = format!("approval:{tenant}:{ticket}");
    transaction.execute(Sql::bind(
        "INSERT INTO _appstruct_product_notifications (id,user_id,tenant_id,event_key,title,body,target,created_at)
         SELECT $1,actor_id,$2,$3,'Escalation approved','Your escalation was approved.',$4,now()
         FROM _appstruct_audit_events WHERE tenant_id=$2 AND record_id=$5
           AND operation='workflow.request_escalation' AND actor_id IS NOT NULL
         ORDER BY occurred_at DESC LIMIT 1 ON CONFLICT (event_key) DO NOTHING",
        [Uuid::now_v7().into(), tenant.into(), event_key.clone().into(), format!("/tickets/{ticket}").into(), ticket.to_string().into()],
    )).await?;
    let updated = transaction
        .execute(Sql::bind(
            "UPDATE escalations SET delivery='delivered', revision=revision+1
         WHERE ticket_id=$1 AND tenant_id=$2 AND delivery='queued' AND EXISTS
         (SELECT 1 FROM _appstruct_product_notifications WHERE event_key=$3 AND tenant_id=$2)",
            [ticket.into(), tenant.into(), event_key.into()],
        ))
        .await?;
    if updated.rows_affected() == 0 && transaction.fetch_optional(Sql::bind(
        "SELECT id FROM escalations WHERE ticket_id=$1 AND tenant_id=$2 AND delivery='delivered'",
        [ticket.into(),tenant.into()],
    )).await?.is_none() {
        return Err(ApiError::Internal);
    }
    transaction.commit().await?;
    Ok(())
}
