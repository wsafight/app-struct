# Deployment

AppStruct produces a standalone Rust API binary, static Web assets, and explicit PostgreSQL
migrations. Read this page when a project already runs locally and you need an immutable release:
build artifacts, runtime configuration, migrate apply as its own step, and rollback.

The CLI does not provision production infrastructure or automatically migrate a
database when the API starts.

`database.dev.migration` only controls `appstruct dev`. Production backend startup is always
unmanaged: it connects to PostgreSQL but never plans, creates, validates, or applies migrations.

## Review and record a release

After building, run `appstruct plan --baseline ../previous` and `appstruct --format json deploy verify`.
Collect `source_id`, `plan_id`, `build_id` and a `checks` array in a separate JSON evidence file.
Each check needs `name`, `status` (`passed`), `expected`, `actual` and `rerun` strings. Include every
scenario in the plan's `verify` list, `runtime_policy`, `migration_rehearsal`, `rls` when enabled,
and the names listed in the optional `scenarios/required.json` string array. Record actual results
for this build in trusted CI. Missing, duplicate, failed and skipped checks block approval.

```bash
candidate=(--baseline ../previous --environment production --evidence ../evidence.json)
appstruct deploy review "${candidate[@]}"
appstruct deploy approve "${candidate[@]}" --review-id "$REVIEW_ID" --actor "$REVIEWER" --action migration
appstruct deploy record "${candidate[@]}" --approval-id "$APPROVAL_ID" --actor "$OPERATOR" --action migration --outcome "$OUTCOME"
```

Review is read-only. After approval, run the separate migration job and record `succeeded` or
`failed`. Obtain a separate approval for `--action application`. Each approval accepts one result.
Source, plan, target, evidence and artifacts must still match. Fly and Railway no longer apply
migrations during deployment. The CLI never deploys or authenticates reviewers. Restrict approvals
and evidence production in CI and protect the archives in `.appstruct/releases/` against changes.

## Build Artifacts

Production Web builds default to the current origin. The generated nginx configuration proxies
`/api/` to the API service. For a separate API origin, set `PUBLIC_API_URL` before building because
Rsbuild embeds it in the Web bundle. `VITE_API_URL` remains accepted for existing deployments:

```bash
# Only for a separate API origin:
# export PUBLIC_API_URL=https://api.example.com
appstruct check
appstruct build
appstruct generate --check
```

A successful build produces:

```text
.appstruct/cache/backend-target/release/appstruct-generated-server
generated/web/dist/
migrations/
.appstruct/schema.snapshot.json
.appstruct/release-manifest.json
```

`appstruct build` finishes by writing a deterministic release manifest containing SHA-256 hashes
and sizes for the backend binary, Web bundle, migrations, schema snapshot, generated ownership
manifest, and project lock. Transfer the manifest with the artifacts and run
`appstruct deploy verify` in Staging or Production before migrations or startup. Missing, changed,
or unsafe artifact paths block promotion. The manifest contains no environment values or secrets,
so one build can be promoted across environments.

Legacy projects without `app/backend` produce `appstruct-generated-backend` instead.

Official templates also include a production `Dockerfile`, a Web image under `deploy/`,
`compose.production.yaml`, and `deploy/smoke.mjs`. Run `appstruct build` before building images;
it prepares locked dependencies and the production Web bundle. The API Dockerfile compiles the
same locked Rust sources inside a Linux build stage, so a macOS host binary is never copied into
a Linux runtime image:

```bash
cp .env.example .env.production
# Set DATABASE_URL to an address reachable from the API container.
# Auth apps also need APPSTRUCT_FRONTEND_URL and APPSTRUCT_ALLOWED_ORIGIN set to the public origin.
# Set production Auth/Mail/File variables in .env.production.
appstruct build
docker compose -f compose.production.yaml build
# Run the migration release job described below before starting services.
docker compose -f compose.production.yaml up -d --wait
node deploy/smoke.mjs http://127.0.0.1:8080
```

The production Compose file contains only the API and Web services. It does not start
PostgreSQL or run migrations. Execute `appstruct migrate status` and `appstruct migrate apply` from
the matching release artifact before starting the new API image.

The API runs as UID 10001 with a read-only root, a bounded temporary directory, and a persistent
`appstruct-files` volume. PostgreSQL and `/metrics` stay internal. Web startup waits for API
readiness. The published Web port defaults to `127.0.0.1:8080`; override `APPSTRUCT_WEB_BIND` and
`APPSTRUCT_WEB_PORT` through the Compose environment when required. Terminate public HTTPS at the
deployment edge. Secure Auth cookies require HTTPS, including when verifying login.

nginx provides SPA fallback, uncached `index.html`, gzip compression, immutable hashed `/static/`
assets, and a 16 MiB request limit. Only the realtime event stream disables proxy buffering;
regular JSON API responses retain it. Missing assets and unknown API routes return 404. Update the
proxy body limit alongside application File/CSV limits when changing those budgets. The API has
a database-aware health check and 60 seconds to drain during Compose shutdown.

Ship the backend binary and Web `dist/` directory as immutable artifacts. The release job that
runs migrations also needs the matching AppStruct CLI, project root marker, migration files,
and schema snapshot. Do not build from a mutable branch inside the production runtime.

## Runtime Configuration

The backend reads configuration from its process environment:

| Variable | Requirement | Meaning |
| --- | --- | --- |
| `DATABASE_URL` | required | PostgreSQL connection URL |
| `APPSTRUCT_DB_MAX_CONNECTIONS` | optional | pool size, default 20 |
| `APPSTRUCT_DB_MIN_CONNECTIONS` | optional | pool floor, default 1 |
| `APPSTRUCT_DB_CONNECT_TIMEOUT_SECS` | optional | connect timeout, default 8 |
| `APPSTRUCT_DB_ACQUIRE_TIMEOUT_SECS` | optional | pool acquire timeout, default 8 |
| `APPSTRUCT_DB_IDLE_TIMEOUT_SECS` | optional | idle connection timeout, default 300 |
| `APPSTRUCT_DB_MAX_LIFETIME_SECS` | optional | connection max lifetime, default 1800 |
| `APPSTRUCT_BIND` | optional | listen address, default `127.0.0.1:3000` |
| `RUST_LOG` | optional | tracing filter |
| `APPSTRUCT_LOG_FORMAT` | optional | `text` (default) or newline-delimited `json`; other values block startup |
| `APPSTRUCT_ENV` | set to `production` for Auth applications | enables production Auth defaults |
| `APPSTRUCT_ALLOWED_ORIGIN` | required when `APPSTRUCT_ENV=production` for Auth; optional CORS allowlist otherwise | exact allowed browser origin |
| `APPSTRUCT_FRONTEND_URL` | required when `APPSTRUCT_ENV=production` | public Web origin |
| `APPSTRUCT_COOKIE_SECURE` | normally `true` in production | Secure attribute for Auth cookies |
| `APPSTRUCT_SESSION_TTL_HOURS` | optional | positive session lifetime, default 720 |
| `APPSTRUCT_AUTH_MAIL_MODE` | `smtp` when production password reset is enabled | Auth mail adapter |
| `APPSTRUCT_SMTP_HOST` | required for SMTP | SMTP relay host |
| `APPSTRUCT_SMTP_PORT` | optional | SMTP relay port |
| `APPSTRUCT_SMTP_USERNAME` | required for SMTP | SMTP credential |
| `APPSTRUCT_SMTP_PASSWORD` | required for SMTP | SMTP secret |
| `APPSTRUCT_SMTP_FROM` | required for SMTP | valid sender mailbox |
| `APPSTRUCT_RESEND_API_KEY` | required for Resend Mail | server-side API credential |

Inject secrets through the deployment platform. Do not bake `.env`, database credentials, or
SMTP credentials into an image or static Web assets. Terminate TLS at a trusted reverse proxy
or load balancer and use a TLS-protected PostgreSQL connection as required by the environment.

## Release Order

Run each release against one immutable artifact set:

1. Back up the database according to the service recovery policy.
2. Run `appstruct --project <release-root> deploy verify` to match promoted artifacts to the build manifest.
3. Set the production `DATABASE_URL` without printing it.
4. Run `appstruct --project <release-root> migrate status`.
5. Run `appstruct --project <release-root> migrate apply` as a dedicated release job.
6. Start the new backend binary with its runtime environment.
7. Publish `generated/web/dist/` with SPA fallback to `index.html`.
8. Check `GET /health/live`, `GET /health/ready`, `GET /openapi.json`, login when enabled, and
   one authorized CRUD journey before retiring the previous release.

Migration apply uses an advisory lock, validates ordered history and checksums, and checks live
catalog drift after all pending migrations complete. A dirty non-transactional migration,
checksum mismatch, history gap, or drift blocks the release and requires investigation.

## Process And Network Model

Bind the backend to an internal interface such as `0.0.0.0:3000` only when the runtime network
requires it. Expose it through a reverse proxy that provides HTTPS, request size limits, access
logs, and deployment-level timeouts. Serve the Web directory from a static host or CDN and
route unknown application paths back to `index.html`.

The generated backend exposes `/health/live` for process liveness, `/health/ready` for a database
ping, and a Prometheus-compatible `/metrics` endpoint with readiness, bounded HTTP histograms and
job attempt metrics. See [Metrics And Database Workloads](observability.md) for labels and queries.
Successful responses include `X-Request-Id`; an incoming request ID is preserved and otherwise the
backend creates one. Keep the old release available until readiness and a database-backed smoke
journey both succeed.

Auth, Mail, and File configuration is validated before the listener begins serving requests.
Invalid environment values return a startup error and a non-zero process status; they do not
panic. Treat repeated startup failures as a deployment configuration problem rather than a
liveness failure.

The backend handles `SIGINT` and `SIGTERM`. On either signal it initiates HTTP graceful shutdown,
stops the Jobs worker, waits for the in-flight job handler and HTTP requests to finish, and only
then releases the database connection. Configure the platform termination grace period to exceed
the longest permitted request and job-handler duration.

When Mail and Jobs are both enabled, the default application starts a worker filtered to
`mail.send`; it cannot claim unrelated custom jobs. Applications that own a custom entrypoint can
register a comprehensive handler with `AppExtensions::builder().job_handler(handler)` before
constructing `Application`. If Jobs is enabled without Mail or a registered handler, startup logs
a warning and leaves the worker stopped rather than consuming jobs it cannot handle.

## Failure And Rollback

If migration apply fails, do not start the new backend. Preserve logs and migration history,
then repair the failed release according to the reviewed migration procedure. Never modify the
checksum of a migration already recorded by a database.

If the application fails after a compatible migration, route traffic back to the previous
backend and Web artifacts. AppStruct does not provide automatic down migrations; incompatible
database rollback requires a reviewed forward repair or a database restore.

## First-Deployment Acceptance

`node deploy/smoke.mjs <web-origin>` probes liveness, readiness, request IDs, OpenAPI, the Web shell,
SPA fallback, asset 404s and the private metrics boundary. It performs no writes. Complete a login
and an authorized CRUD journey using the application's expected roles before switching traffic.

The repository automates a disposable minimal application's release build, migrations (including a
second no-op apply), real production Compose images, desktop/mobile Web loading, same-origin API
requests and revision-checked CRUD:

```bash
APPSTRUCT_E2E_DATABASE_URL=postgresql://localhost/appstruct_deployment_test \
  bash scripts/run-deployment-e2e.sh
```

This command resets the dedicated test database's public schema. On hosts without Docker,
`--native` checks the release binary and production bundle through a test proxy; it does not verify
nginx, image compatibility, or container isolation. The Linux workflow runs the real containers
and is a release prerequisite. Native checks passed locally; container checks require Linux CI.

## See also

- [Installation](installation.md) for the CLI used in the release
- [Upgrading](upgrading.md) before changing generated code and schema together
- [Migration lint](migration-lint.md) before `migrate apply`
