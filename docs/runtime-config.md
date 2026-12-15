# Runtime and network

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

Review the [release order and rollback procedure](deployment.md).
