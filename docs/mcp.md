# Connect an MCP client

## Connect a project

In a stdio-capable agent client, set the executable to `appstruct` and pass `mcp`, `--project` and the absolute project path as arguments. The CLI must be on the client's `PATH`. From the repository root the equivalent command is:

```bash
appstruct mcp --project "$PWD/starters/b2b-crm-ticketing"
```

The process waits for requests. Let the client launch it. Don't chain validation commands after the server.

## Inspect before editing

Call `appstruct_context` with `{"object":"Ticket.close"}`. Check that `source.file` points at `spec/support.yaml`, then follow the [ticket example](agent-workflow.md) to review roles, required inputs and runtime scenarios.

| Tool | Purpose |
| --- | --- |
| `appstruct_schema`, `appstruct_check` | Retrieve JSON Schema and validate declarations and extension symbols |
| `appstruct_context`, `appstruct_impact` | Locate objects and inspect generated impact |
| `appstruct_plan` | Supply a separate project directory as `baseline` and recheck with `expect` |
| `appstruct_access_matrix`, `appstruct_access_preview` | Inspect rules and preview a sample actor |
| `appstruct_migrate_plan`, `appstruct_migrate_lint` | Review SQL and migration risk |

## Control file writes

- Pass `{"check":true}` to `appstruct_generate` for drift detection. Omitting it regenerates artifacts.
- Restrict `appstruct_db_pull` with a `tables` array. The default `diff` mode and `check` need an existing draft. `create` writes a local file. Manage database read and local write permissions separately.

Use separate jobs for migrations and production approvals. See [release review](release-review.md).
