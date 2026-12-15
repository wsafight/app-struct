# Overview and quick start

AppStruct compiles a declarative, multi-file YAML App Spec into a typed intermediate representation (IR). The same IR drives PostgreSQL migrations, a Rust API, OpenAPI, a TypeScript client and React admin pages.

## Run the demo

With Docker Compose installed, run this from the AppStruct repository root:

```bash
docker compose -f docker-compose.demo.yaml up --build
```

Open the [local demo](http://localhost:8080), register, create an organization and add a project and a task. Switch to another organization and check that the records are no longer visible. You don't need Rust or PostgreSQL on the host.

Press `Ctrl+C` to stop the services. Remove the containers and network from the same directory:

```bash
docker compose -f docker-compose.demo.yaml down
```

## Find the right file

| Location | Responsibility |
| --- | --- |
| `appstruct.yaml` | Database, modules, preset and `includes` |
| `spec/*.yaml` | Entities, fields, permissions and transitions |
| `app/backend/`, `app/web/` | Custom policies, hooks and pages |
| `migrations/` | Review and commit SQL. Never rewrite applied migrations. |
| `generated/` | Compiler output. Do not edit by hand. |

## Start your project

- **Existing project**: [look up CLI commands](cli.md) and check what they change.
- **New application**: [install the CLI](installation.md), then [choose a template and development database](create-project.md).
- **Working with an agent**: [trace a CRM ticket from resolved to closed](agent-workflow.md).
- **Existing data**: [inspect PostgreSQL with a read-only account](database-preview.md) before importing a schema.
