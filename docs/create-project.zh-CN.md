# 创建项目

先[安装 CLI](installation.zh-CN.md)。按需要选择下面一种模板；每组命令都从新项目的父目录开始。

## 交互式创建项目

在终端运行 `appstruct init`，输入项目名并选择 `minimal`、`dashboard` 或 `saas`。
命令会创建对应模板，并提示下一步的 `cd` 和 `appstruct dev`。无终端或使用 JSON 输出时，
请传入完整参数 `appstruct init <name> --template <template>`。现有脚本仍可使用
`appstruct new`。数据库模式可通过 `--database-mode external|managed` 独立选择，
API/Web 端口可通过 `--api-port`、`--web-port` 设置；交互流程会询问这些选项。
脚本中未指定时使用模板默认数据库模式和 3000/5173 端口。端口保存在项目中被忽略的 `.env`，
`appstruct dev` 会读取它们，命令行端口参数仍可覆盖。认证和租户能力目前随模板确定。

## 使用外部 PostgreSQL 开始

`minimal` 模板需要已有数据库：

```bash
appstruct init notes --template minimal
cd notes
cp .env.example .env
```

使用常规 PostgreSQL 管理流程创建数据库，然后编辑 `.env`，使 `DATABASE_URL` 包含正确的用户、密码、主机、端口和数据库。示例 URL 仅在本地开发中禁用 TLS。

校验环境并启动应用：

```bash
export DATABASE_URL=postgresql://user:password@127.0.0.1:5432/notes
appstruct migrate dev --accept
appstruct doctor
appstruct dev
```

外部模式默认使用 `database.dev.migration: unmanaged`，因此显式迁移命令会在首次启动前初始化数据库。开发服务器随后会生成并构建后端，使用已提交的 pnpm 锁安装 Web 依赖，并启动两个服务。必要时覆盖端口：

```bash
appstruct dev --api-port 3100 --web-port 5200
```

端口必须非零且互不相同。外部模式永远不会启动或停止 PostgreSQL。

## 使用托管 PostgreSQL 开始

`dashboard` 模板包含 `compose.yaml`，默认使用托管模式：

```bash
appstruct init project-hub --template dashboard
cd project-hub
appstruct doctor
appstruct dev
```

托管模式只启动 Compose 的 `postgres` 服务。在 Ctrl-C 时，仅当当前开发会话启动了该服务才会停止它，并保留命名的数据库卷。如果服务已经在运行，AppStruct 会让它继续运行。

托管模式默认使用 `database.dev.migration: prompt`。首次启动会显示安全计划并在创建或应用迁移前询问；之后当数据库已是最新时不再询问。使用 `auto` 进行受控自动化，`never` 只做只读兼容性强制，或 `unmanaged` 在启动时不让 AppStruct 检查迁移或 schema 状态。

仅在覆盖托管默认值时才将 `.env.example` 复制为 `.env`。进程环境变量优先于 `.env` 中的值；密钥永远不会写入生成产物或命令输出。

## 从 SaaS 预设开始

`saas` 模板同样使用托管 PostgreSQL，并锁定 `appstruct/saas@1`：

```bash
appstruct init saas-demo --template saas
cd saas-demo
appstruct preset show
appstruct doctor
appstruct dev
```

注册后，创建组织并使用生成的 Project 和 Task 资源。两者都是租户隔离且带审计的。开发默认在 `.appstruct/files` 下捕获邮件和本地文件；Jobs/Outbox 使用 PostgreSQL。用 `appstruct preset show --expanded` 检查生效的模块配置。

新注册使用 `member` 角色。第一个操作员注册后，从受信任主机恰好执行一次配置：

```bash
appstruct auth bootstrap-admin --email admin@example.com
```

生产环境中，通过已审阅的 App Spec 覆盖和运行时环境变量替换 capture/local 提供者。将生成的预设摘要和精确模块版本保留在 `appstruct.lock` 中。Admin 控制台包含只读的邮件/文件检查，以及 Jobs 重试/重放和 schedule 暂停/恢复/立即运行控件。Billing 不在预设版本 1 的范围内。

## 故障排除

导出捆绑的 Draft 2020-12 schema 用于编辑器集成，并在 CI 中使用结构化诊断或严格警告：

```bash
appstruct schema > appstruct.schema.json
appstruct doctor --format json
appstruct check --format json
appstruct check --deny-warnings
```

常见失败包括：

- `DATABASE_URL` 缺失或外部数据库不可达。
- 托管项目缺少 Docker 或 Compose。
- 已安装的 Rust 或 pnpm 版本与项目固定版本不同。
- API 或 Web 端口已被占用。
- 已应用的迁移校验和或实时 PostgreSQL schema 发生漂移。

运行 `appstruct migrate status` 查看迁移历史和漂移详情。AppStruct 不会自动修复校验和、脏历史或 catalog 漂移。

## 下一步

- [升级](upgrading.zh-CN.md)：同步升级 CLI、生成代码和数据库
- [部署](deployment.zh-CN.md)：构建不可变产物并显式执行 migrate apply
- [迁移检查](migration-lint.zh-CN.md)：接受 Schema 变更前的只读风险检查
