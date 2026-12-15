# Deployment

AppStruct produces a standalone Rust API binary, static Web assets, and explicit PostgreSQL
migrations. Read this page when a project already runs locally and you need an immutable release:
build artifacts, runtime configuration, migrate apply as its own step, and rollback.

The CLI does not provision production infrastructure or automatically migrate a
database when the API starts.

`database.dev.migration` only controls `appstruct dev`. Production backend startup is always
unmanaged: it connects to PostgreSQL but never plans, creates, validates, or applies migrations.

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

### Docker Compose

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

## Before going live

1. [Configure the runtime and network](runtime-config.md). Keep secrets out of the build.
2. [Review the release evidence](release-review.md) and approve migrations and application deployment separately.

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
