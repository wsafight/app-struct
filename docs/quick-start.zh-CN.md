# 概览与快速开始

AppStruct 将多文件声明式 YAML App Spec 确定性编译为类型化中间表示（IR）。PostgreSQL 迁移、Rust API、OpenAPI、TypeScript 客户端和 React 管理页面都从这份 IR 生成。

## 运行示例

在装有 Docker Compose 的机器上，从 AppStruct 仓库根目录运行：

```bash
docker compose -f docker-compose.demo.yaml up --build
```

打开 [本地示例](http://localhost:8080)，注册账号，创建组织，再创建一个项目和一条任务。切换到另一个组织，确认看不到刚才的记录。这个示例不需要在主机上安装 Rust 或 PostgreSQL。

按 `Ctrl+C` 停止服务，再从同一目录移除容器和网络：

```bash
docker compose -f docker-compose.demo.yaml down
```

## 找到要改的文件

| 位置 | 用途 |
| --- | --- |
| `appstruct.yaml` | 配置数据库、模块、预设和 `includes` |
| `spec/*.yaml` | 声明实体、字段、权限和状态转换 |
| `app/backend/`、`app/web/` | 编写自定义策略、Hook 和页面 |
| `migrations/` | 审查并提交 SQL，已应用的迁移不能改写 |
| `generated/` | 编译器管理的产物，不要直接编辑 |

## 开始自己的项目

- **手头已有项目**：[按任务查 CLI 命令](cli.zh-CN.md)，确认执行后会修改什么。
- **从空项目开始**：[安装 CLI](installation.zh-CN.md)，再[选择模板和开发数据库](create-project.zh-CN.md)。
- **让 Agent 修改业务规则**：[跟踪 CRM 工单从已解决到已关闭的转换](agent-workflow.zh-CN.md)。
- **已经有数据**：[用只读账号检查 PostgreSQL](database-preview.zh-CN.md)，再决定是否导入结构。
