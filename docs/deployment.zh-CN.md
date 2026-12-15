# 部署

AppStruct 产出独立的 Rust API 二进制、静态 Web 资源和显式 PostgreSQL 迁移。本地已经能跑起来之后，用本页做不可变发布：构建产物、运行时配置、把 migrate apply 作为独立步骤，以及回滚。

CLI 不会配置生产基础设施，也不会在 API 启动时自动迁移数据库。

`database.dev.migration` 只控制 `appstruct dev`。生产后端启动始终是 unmanaged：它会连接 PostgreSQL，但从不规划、创建、校验或应用迁移。

## 构建产物

生产 Web 构建默认使用当前 origin。生成的 nginx 配置会把 `/api/` 代理到 API 服务。对于独立的 API origin，请在构建前设置 `PUBLIC_API_URL`，Rsbuild 会把它嵌入 Web 包。已有部署仍可继续使用 `VITE_API_URL`：

```bash
# Only for a separate API origin:
# export PUBLIC_API_URL=https://api.example.com
appstruct check
appstruct build
appstruct generate --check
```

成功构建会产出：

```text
.appstruct/cache/backend-target/release/appstruct-generated-server
generated/web/dist/
migrations/
.appstruct/schema.snapshot.json
.appstruct/release-manifest.json
```

`appstruct build` 最后会生成确定性的发布清单，记录后端二进制、Web 包、迁移、schema snapshot、
生成 ownership manifest 和项目锁文件的 SHA-256 与大小。把清单和产物一起传到 Staging 或
Production，并在迁移或启动前执行 `appstruct deploy verify`；任何缺失、修改或路径异常都会
阻断晋级。清单不包含环境变量和密钥，同一构建可在不同环境复用。

### Docker Compose

官方模板还包含生产 `Dockerfile`、`deploy/` 下的 Web 镜像、`compose.production.yaml` 以及 `deploy/smoke.mjs`。构建镜像前请运行 `appstruct build`；它会准备锁定依赖和生产 Web 包。API Dockerfile 在 Linux 构建阶段编译同一套锁定的 Rust 源码，因此 macOS 主机二进制永远不会被复制进 Linux 运行时镜像：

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

生产 Compose 文件只包含 API 和 Web 服务。它不会启动 PostgreSQL 或运行迁移。在启动新的 API 镜像之前，从匹配的发布产物执行 `appstruct migrate status` 和 `appstruct migrate apply`。

API 以 UID 10001 运行，根文件系统只读，临时目录有界，并使用持久的 `appstruct-files` 卷。PostgreSQL 和 `/metrics` 保持内部。Web 启动会等待 API 就绪。对外发布的 Web 端口默认是 `127.0.0.1:8080`；需要时通过 Compose 环境覆盖 `APPSTRUCT_WEB_BIND` 和 `APPSTRUCT_WEB_PORT`。在部署边缘终止公共 HTTPS。安全 Auth cookie 需要 HTTPS，包括验证登录时。

nginx 提供 SPA 回退、不缓存的 `index.html`、gzip 压缩、对带哈希 `/static/` 资源的长期不可变缓存，以及 16 MiB 请求限制。只有实时事件流会关闭代理缓冲；普通 JSON API 响应保留代理缓冲。缺失资源和未知 API 路由返回 404。更改 File/CSV 限额时，请同步更新代理的请求体限制。API 具有感知数据库的健康检查，并在 Compose 关闭时有 60 秒排空时间。

将后端二进制和 Web `dist/` 目录作为不可变产物交付。运行迁移的发布作业还需要匹配的 AppStruct CLI、项目根标记、迁移文件和 schema 快照。不要在生产运行时内从可变分支构建。

## 上线前

1. [配置运行环境和网络](runtime-config.zh-CN.md)，确保密钥不进入构建产物。
2. [审查发布证据](release-review.zh-CN.md)，分别批准数据库迁移和应用部署。

## 发布顺序

每次发布都针对一套不可变产物执行：

1. 按服务恢复策略备份数据库。
2. 运行 `appstruct --project <release-root> deploy verify`，确认晋级产物与构建清单一致。
3. 设置生产 `DATABASE_URL`，不要打印它。
4. 运行 `appstruct --project <release-root> migrate status`。
5. 将 `appstruct --project <release-root> migrate apply` 作为专用发布作业运行。
6. 用其运行时环境启动新的后端二进制。
7. 发布 `generated/web/dist/`，并对未知路径做 SPA 回退到 `index.html`。
8. 在退役先前发布之前，检查 `GET /health/live`、`GET /health/ready`、`GET /openapi.json`、启用时的登录，以及一次已授权的 CRUD 旅程。

迁移 apply 使用 advisory lock，校验有序历史和校验和，并在所有待处理迁移完成后检查实时 catalog 漂移。脏的非事务迁移、校验和不匹配、历史缺口或漂移会阻断发布，需要调查。

## 失败与回滚

如果迁移 apply 失败，不要启动新后端。保留日志和迁移历史，然后按已审阅的迁移流程修复失败的发布。永远不要修改数据库已记录迁移的校验和。

如果应用在兼容迁移之后失败，将流量路由回先前的后端和 Web 产物。AppStruct 不提供自动 down 迁移；不兼容的数据库回滚需要已审阅的前向修复或数据库还原。

## 首次部署验收

`node deploy/smoke.mjs <web-origin>` 探测存活、就绪、请求 ID、OpenAPI、Web shell、SPA 回退、资源 404 以及私有 metrics 边界。它不执行写入。在切换流量之前，使用应用预期的角色完成登录和一次已授权的 CRUD 旅程。

仓库会自动化一次性最小应用的发布构建、迁移（包括第二次空操作 apply）、真实生产 Compose 镜像、桌面/移动 Web 加载、同源 API 请求以及带修订检查的 CRUD：

```bash
APPSTRUCT_E2E_DATABASE_URL=postgresql://localhost/appstruct_deployment_test \
  bash scripts/run-deployment-e2e.sh
```

此命令会重置专用测试数据库的 public schema。在没有 Docker 的主机上，`--native` 通过测试代理检查发布二进制和生产包；它不验证 nginx、镜像兼容性或容器隔离。Linux workflow 运行真实容器，是发布前置条件。原生检查已在本地通过；容器检查需要 Linux CI。

## 下一步

- [安装](installation.zh-CN.md)：发布流程使用的 CLI
- [升级](upgrading.zh-CN.md)：同时变更生成代码和 schema 之前
- [迁移检查](migration-lint.zh-CN.md)：`migrate apply` 之前
