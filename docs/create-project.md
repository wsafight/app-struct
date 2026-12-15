# Create a project

[Install the CLI](installation.md) first. Choose one template. Start each example in the parent directory of the new project.

## Create A Project Interactively

Run `appstruct init` in a terminal to enter a project name and select `minimal`, `dashboard`, or
`saas`. The command creates the selected template and prints the next `cd` and `appstruct dev`
command. Use `appstruct init <name> --template <template>` when running without a terminal or
requesting JSON output. Choose `--database-mode external|managed` and optional `--api-port` and
`--web-port` independently of the template. In the interactive flow these are prompted; in scripts,
omitted values use the template's database mode and ports 3000/5173. The ports are saved in the
project's ignored `.env` and used by `appstruct dev`; CLI port flags override them. Authentication
and tenant capabilities currently follow the template. `appstruct new` remains available for
existing scripts.

## Start With External PostgreSQL

The `minimal` template expects an existing database:

```bash
appstruct init notes --template minimal
cd notes
cp .env.example .env
```

Create the database using your normal PostgreSQL administration workflow, then edit `.env`
so `DATABASE_URL` contains the correct user, password, host, port, and database. The example
URL disables TLS for local development only.

Validate the environment and start the application:

```bash
export DATABASE_URL=postgresql://user:password@127.0.0.1:5432/notes
appstruct migrate dev --accept
appstruct doctor
appstruct dev
```

External mode defaults to `database.dev.migration: unmanaged`, so the explicit migration command
initializes the database before the first start. The dev server then generates and builds the
backend, installs Web dependencies with the committed pnpm lock, and starts both services.
Override the ports when necessary:

```bash
appstruct dev --api-port 3100 --web-port 5200
```

The ports must be non-zero and different. External mode never starts or stops PostgreSQL.

## Start With Managed PostgreSQL

The `dashboard` template includes `compose.yaml` and defaults to managed mode:

```bash
appstruct init project-hub --template dashboard
cd project-hub
appstruct doctor
appstruct dev
```

Managed mode starts only the Compose `postgres` service. On Ctrl-C it stops that service only
when the current dev session started it, and it preserves the named database volume. If the
service was already running, AppStruct leaves it running.

Managed mode defaults to `database.dev.migration: prompt`. The first start displays a safe plan
and asks before creating or applying migrations; later starts do not ask when the database is
current. Use `auto` for controlled automation, `never` for read-only compatibility enforcement,
or `unmanaged` to start without AppStruct inspecting migration or schema state.

Copy `.env.example` to `.env` only when overriding managed defaults. Process environment
variables take precedence over values in `.env`; secrets are never written into generated
artifacts or command output.

## Start From The SaaS Preset

The `saas` template also uses managed PostgreSQL and locks `appstruct/saas@1`:

```bash
appstruct init saas-demo --template saas
cd saas-demo
appstruct preset show
appstruct doctor
appstruct dev
```

After registration, create an organization and use the generated Project and Task resources. Both
are tenant-isolated and audited. Development defaults to capture mail and local files under
`.appstruct/files`; Jobs/Outbox uses PostgreSQL. Inspect the effective module configuration with
`appstruct preset show --expanded`.

New registrations use the `member` role. After the first operator registers, provision that
account exactly once from a trusted host:

```bash
appstruct auth bootstrap-admin --email admin@example.com
```

For production, replace capture/local providers through reviewed App Spec overrides and runtime
environment variables. Keep the generated preset digest and exact module versions in
`appstruct.lock`. The Admin console includes read-only mail/file inspection plus Jobs retry/replay
and schedule pause/resume/run-now controls. Billing is not part of preset version 1.

## Troubleshooting

Export the bundled Draft 2020-12 schema for editor integration, and use structured diagnostics
or strict warnings in CI:

```bash
appstruct schema > appstruct.schema.json
appstruct doctor --format json
appstruct check --format json
appstruct check --deny-warnings
```

Common failures are:

- `DATABASE_URL` is absent or the external database is unreachable.
- Docker or Compose is unavailable for a managed project.
- the installed Rust or pnpm version differs from the project pins.
- API or Web ports are already in use.
- an applied migration checksum or the live PostgreSQL schema has drifted.

Run `appstruct migrate status` for migration history and drift details. AppStruct does not
repair checksum, dirty-history, or catalog drift automatically.

## See also

- [Upgrading](upgrading.md) for lockstep CLI, generated code, and database changes
- [Deployment](deployment.md) for immutable artifacts and explicit migrate apply
- [Migration lint](migration-lint.md) before accepting a schema change
