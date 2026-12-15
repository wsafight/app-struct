# 运行环境与网络

## 运行时配置

后端从进程环境读取配置：

| 变量 | 要求 | 含义 |
| --- | --- | --- |
| `DATABASE_URL` | 必需 | PostgreSQL 连接 URL |
| `APPSTRUCT_DB_MAX_CONNECTIONS` | 可选 | 连接池大小，默认 20 |
| `APPSTRUCT_DB_MIN_CONNECTIONS` | 可选 | 连接池下限，默认 1 |
| `APPSTRUCT_DB_CONNECT_TIMEOUT_SECS` | 可选 | 连接超时，默认 8 |
| `APPSTRUCT_DB_ACQUIRE_TIMEOUT_SECS` | 可选 | 连接池获取超时，默认 8 |
| `APPSTRUCT_DB_IDLE_TIMEOUT_SECS` | 可选 | 空闲连接超时，默认 300 |
| `APPSTRUCT_DB_MAX_LIFETIME_SECS` | 可选 | 连接最大生存期，默认 1800 |
| `APPSTRUCT_BIND` | 可选 | 监听地址，默认 `127.0.0.1:3000` |
| `RUST_LOG` | 可选 | tracing 过滤器 |
| `APPSTRUCT_LOG_FORMAT` | 可选 | `text`（默认）或逐行 JSON 日志；其他值会阻断启动 |
| `APPSTRUCT_ENV` | Auth 应用设为 `production` | 启用生产 Auth 默认值 |
| `APPSTRUCT_ALLOWED_ORIGIN` | Auth 在 `APPSTRUCT_ENV=production` 时必需；否则为可选 CORS 允许列表 | 精确允许的浏览器 origin |
| `APPSTRUCT_FRONTEND_URL` | `APPSTRUCT_ENV=production` 时必需 | 公共 Web origin |
| `APPSTRUCT_COOKIE_SECURE` | 生产中通常为 `true` | Auth cookie 的 Secure 属性 |
| `APPSTRUCT_SESSION_TTL_HOURS` | 可选 | 正数会话生存期，默认 720 |
| `APPSTRUCT_AUTH_MAIL_MODE` | 启用生产密码重置时为 `smtp` | Auth 邮件适配器 |
| `APPSTRUCT_SMTP_HOST` | SMTP 必需 | SMTP 中继主机 |
| `APPSTRUCT_SMTP_PORT` | 可选 | SMTP 中继端口 |
| `APPSTRUCT_SMTP_USERNAME` | SMTP 必需 | SMTP 凭据 |
| `APPSTRUCT_SMTP_PASSWORD` | SMTP 必需 | SMTP 密钥 |
| `APPSTRUCT_SMTP_FROM` | SMTP 必需 | 有效发件邮箱 |
| `APPSTRUCT_RESEND_API_KEY` | Resend Mail 必需 | 服务端 API 凭据 |

通过部署平台注入密钥。不要把 `.env`、数据库凭据或 SMTP 凭据烘焙进镜像或静态 Web 资源。在受信任的反向代理或负载均衡器上终止 TLS，并按环境要求使用受 TLS 保护的 PostgreSQL 连接。

## 进程与网络模型

仅当运行时网络需要时，才将后端绑定到内部接口，例如 `0.0.0.0:3000`。通过提供 HTTPS、请求大小限制、访问日志和部署级超时的反向代理对外暴露。从静态主机或 CDN 提供 Web 目录，并将未知应用路径路由回 `index.html`。

生成的后端暴露 `/health/live` 用于进程存活，`/health/ready` 用于数据库 ping，以及兼容 Prometheus 的 `/metrics` 端点，包含就绪、有界 HTTP 直方图和 job attempt 指标。标签和查询见 [指标与数据库工作负载](observability.md)。成功响应包含 `X-Request-Id`；传入的请求 ID 会被保留，否则由后端创建。在就绪检查和一次基于数据库的冒烟旅程都成功之前，保留旧发布可用。

Auth、Mail 和 File 配置会在监听器开始服务请求之前校验。无效的环境值会返回启动错误和非零进程状态；它们不会 panic。将反复的启动失败视为部署配置问题，而不是存活失败。

后端处理 `SIGINT` 和 `SIGTERM`。收到任一信号后，它会启动 HTTP 优雅关闭，停止 Jobs worker，等待进行中的 job handler 和 HTTP 请求完成，然后才释放数据库连接。将平台终止宽限期配置为超过最长允许的请求和 job-handler 持续时间。

当 Mail 和 Jobs 都启用时，默认应用会启动一个过滤为 `mail.send` 的 worker；它不能领取无关的自定义 jobs。拥有自定义入口的应用可以在构造 `Application` 之前用 `AppExtensions::builder().job_handler(handler)` 注册综合 handler。如果启用了 Jobs 但没有 Mail 或已注册的 handler，启动会记录警告并让 worker 保持停止，而不是消费它无法处理的 jobs。

继续检查[发布顺序和回滚方案](deployment.zh-CN.md)。
