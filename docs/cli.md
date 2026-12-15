# CLI reference

Run `appstruct` at the project root or use `--project` to select a project from elsewhere. Check the options in the installed version:

```bash
appstruct --version
appstruct --help
appstruct db pull --help
```

## Inspect and compare

| Command | Purpose |
| --- | --- |
| `appstruct doctor` | Check the toolchain, database connection and pending migrations |
| `appstruct check --deny-warnings` | Validate declarations and extension symbols, treating warnings as failures |
| `appstruct context Ticket.close` | Locate an object, its declaration and its direct dependencies |
| `appstruct plan --baseline ../baseline --format json` | Compare a separate baseline project and list verification scenarios |
| `appstruct generate --check` | Detect drift without replacing generated files |
| `appstruct migrate plan` | Compare the schema snapshot and preview SQL |
| `appstruct migrate lint --deny-warnings` | Identify risks before accepting a migration |

`plan` compares projects; `migrate plan` compares schemas. Neither applies migrations. For access changes, also [preview permissions](access-preview.md) and [verify at runtime](agent-workflow.md).

## Create and generate

| Command | Effect |
| --- | --- |
| `appstruct init notes --template minimal` | Create a directory using a [project template](create-project.md) |
| `appstruct db pull --review` | Inspect database metadata and write a local draft after confirmation |
| `appstruct generate` | Update compiler-managed artifacts |
| `appstruct dev` | Start development services. Managed mode can start PostgreSQL and handle migrations. |
| `appstruct build` | Build production artifacts and a release manifest |

## Database and release

Verify the target of `DATABASE_URL` first. Process environment variables take precedence over `.env`.

- `appstruct migrate dev --accept` creates a development migration and snapshot. With a configured connection it also applies migrations. Do not use it for a read-only preview.
- `appstruct migrate baseline` only compares structure. Adding `--accept` writes baseline files and database history without executing initial table creation SQL. See [existing databases](existing-database.md).
- `appstruct migrate status` inspects history; `appstruct migrate apply` executes pending migrations.
- `appstruct deploy verify` checks the build manifest. It does not replace [release review and approval](release-review.md).
