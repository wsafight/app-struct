# Change a ticket rule with an agent

Only a support agent can close a resolved ticket, and a reason is required. The CRM starter already implements this requirement. [Install the CLI](installation.md), then start at the repository root:

```bash
cd starters/b2b-crm-ticketing
appstruct context Ticket.close
```

## Locate the declaration

`source.file` points to [spec/support.yaml](../starters/b2b-crm-ticketing/spec/support.yaml). `api` is `/api/tickets/{id}/_transitions/close` and `component` is `WorkflowActions`. Have the agent edit the declaration under `entities.Ticket.workflow.transitions`, preserve handwritten extensions and leave `generated/` alone.

```yaml
close:
  from: [resolved]
  to: closed
  input: CloseTicketInput
  assign: { close_reason: reason }
  access: { role: support_agent }
```

Under `value_objects` in the same file, `CloseTicketInput` requires a string named `reason`. The assignment writes it to `close_reason` in the same transaction as the state change. Requiring a form field alone would not protect API calls.

## Compare the candidate and baseline

Keep a complete copy of the project before the change in a separate `../baseline` directory. In the candidate project, run:

```bash
appstruct check --deny-warnings
appstruct access preview --entity Ticket --authenticated \
  --role support_agent --tenant-id 01990000-0000-7000-8000-000000000001
appstruct plan --baseline ../baseline --format json
```

The sample tenant ID is used only to preview declared entity and field access. Omitting it for a tenant-scoped `Ticket` yields `RequiresTenant`. The preview does not decide whether a particular ticket can transition to `closed`.

Review the scenarios in `verify`. Save `plan_id` as `PLAN_ID` and recheck before submitting:

```bash
appstruct plan --baseline ../baseline --expect "$PLAN_ID"
```

On `stale_plan`, compare again and review what changed. `plan` neither connects to a database nor writes files. Role differences cover only statically decidable single-role declarations. `runtime_policy: not_evaluated` means custom authorization has not run.

## Verify at runtime

Run the CRM acceptance script from the AppStruct repository root. It copies the bundled starter and uses a temporary database. It does not test a candidate in another directory. See [workflows](workflows.md) for prerequisites and options.

```bash
bash scripts/run-agent-crm-e2e.sh
```

In your own project, verify that support agents can submit a reason, a missing reason fails, ordinary members and other tenants cannot close the ticket, and stale revisions cannot overwrite newer data. Send the actual results to [release review](release-review.md).
