# 用 Agent 修改工单规则

需求：只有客服能关闭已解决的工单，关单必须填写原因。仓库里的 CRM 示例已经实现了这条规则，可以直接核对结果。先[安装 CLI](installation.zh-CN.md)，再从仓库根目录进入示例：

```bash
cd starters/b2b-crm-ticketing
appstruct context Ticket.close
```

## 定位声明

`source.file` 指向 [spec/support.yaml](../starters/b2b-crm-ticketing/spec/support.yaml)。`api` 是 `/api/tickets/{id}/_transitions/close`，`component` 是 `WorkflowActions`。Agent 应修改 `entities.Ticket.workflow.transitions` 下的声明，保留现有手写扩展，不直接改 `generated/`。

```yaml
close:
  from: [resolved]
  to: closed
  input: CloseTicketInput
  assign: { close_reason: reason }
  access: { role: support_agent }
```

`CloseTicketInput` 在同一文件的 `value_objects` 下声明了必填字符串 `reason`。`assign` 把它写入 `close_reason`，与状态变更在同一事务中提交。只给前端表单加必填提示无法约束 API 调用。

## 比较候选项目和基线

把变更前的完整项目放在独立目录 `../baseline`。在候选项目中执行：

```bash
appstruct check --deny-warnings
appstruct access preview --entity Ticket --authenticated \
  --role support_agent --tenant-id 01990000-0000-7000-8000-000000000001
appstruct plan --baseline ../baseline --format json
```

示例租户 ID 只用于预览实体和字段的声明式权限。`Ticket` 是租户资源，省略它会返回 `RequiresTenant`。这项检查不判断当前工单能否执行 `close`。

检查 `verify` 中的场景，记录 `plan_id`。把它设为 `PLAN_ID` 后，在提交前复核：

```bash
appstruct plan --baseline ../baseline --expect "$PLAN_ID"
```

出现 `stale_plan` 时重新比较并审查变化。`plan` 不连接数据库，也不写文件。角色差异只涵盖能静态判定的单角色声明；`runtime_policy: not_evaluated` 表示没有执行自定义授权。

## 验证运行结果

从 AppStruct 仓库根目录运行 CRM 验收脚本。它复制仓库中的示例并使用临时数据库，不会自动测试其他目录里的候选项目。依赖和运行选项见[实体工作流](workflows.zh-CN.md)。

```bash
bash scripts/run-agent-crm-e2e.sh
```

在自己的项目中也要验证：客服能提交原因，缺少原因会失败，普通成员和其他租户不能关单，旧修订不会覆盖新数据。把实际结果交给[发布审查](release-review.zh-CN.md)。
