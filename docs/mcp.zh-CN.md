# 接入 MCP

## 连接项目

在支持 stdio 的 Agent 客户端中，把可执行文件设为 `appstruct`，参数设为 `mcp`、`--project` 和项目的绝对路径。CLI 必须在客户端的 `PATH` 中。下面以仓库根目录为例：

```bash
appstruct mcp --project "$PWD/starters/b2b-crm-ticketing"
```

这是持续等待客户端请求的进程。由客户端启动即可，不要把后续校验命令串在它后面。

## 先查询，再修改

调用 `appstruct_context`，参数为 `{"object":"Ticket.close"}`，确认 `source.file` 指向 `spec/support.yaml`。再让 Agent 按[工单示例](agent-workflow.zh-CN.md)核对角色、必填输入和验收场景。

| 工具 | 用途 |
| --- | --- |
| `appstruct_schema`、`appstruct_check` | 获取 JSON Schema、检查声明和扩展符号 |
| `appstruct_context`、`appstruct_impact` | 定位对象和生成影响范围 |
| `appstruct_plan` | 用 `baseline` 指定独立项目目录，传 `expect` 复核计划 |
| `appstruct_access_matrix`、`appstruct_access_preview` | 检查声明和示例操作者的权限 |
| `appstruct_migrate_plan`、`appstruct_migrate_lint` | 审阅 SQL 和迁移风险 |

## 控制文件写入

- `appstruct_generate` 传 `{"check":true}` 只检查漂移；省略时会重新生成产物。
- `appstruct_db_pull` 的 `tables` 数组限制选表。默认 `diff` 和 `check` 需要已有草稿，`create` 会写入本地文件。数据库读取权限与本地文件写入权限分开管理。

迁移执行和生产审批由独立作业负责，见[发布审查](release-review.zh-CN.md)。
