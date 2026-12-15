# 发布审查与审批

## 收集构建证据

构建后，在同一份源码上执行 `appstruct plan --baseline ../previous`，从计划获取 `plan_id`、`source_id` 和 `verify`。用 `appstruct --format json deploy verify` 获取 `build_id`。在隔离环境演练迁移并验证这个构建，由可信的 CI 作业生成 `evidence.json`（放在源码目录之外）：

```json
{
  "source_id": "<source_id>",
  "plan_id": "<plan_id>",
  "build_id": "<build_id>",
  "checks": [
    {"name":"runtime_policy","status":"passed","expected":"member: 403","actual":"member: 403","rerun":"run-policy-tests"}
  ]
}
```

示例只展示一项检查。必须逐项包含 `verify` 中的场景、`runtime_policy`、`migration_rehearsal`，启用 RLS 时还要有 `rls`。项目可在 `scenarios/required.json` 中用字符串数组声明更多必测项。缺失、重复、跳过或失败均阻止审批。仅有编译检查或其他源码变体的报告不能作为候选构建的运行证据。

## 审批与登记

```bash
candidate=(--baseline ../previous --environment production --evidence ../evidence.json)
appstruct deploy review "${candidate[@]}"
appstruct deploy approve "${candidate[@]}" --review-id "$REVIEW_ID" --actor "$REVIEWER" --action migration
appstruct deploy record "${candidate[@]}" --approval-id "$APPROVAL_ID" --actor "$OPERATOR" --action migration --outcome "$OUTCOME"
```

`review` 只读。审核者核对输出后把 `review_id` 传给 `approve`，由独立作业执行获准的操作，再用 `record` 登记 `succeeded` 或 `failed`。应用发布必须另用 `--action application` 审批、登记。每次审批只接受一次结果；失败后重试需重新审批。源码、计划、报告、目标环境或构建变化后必须重新审查。Fly 和 Railway 模板不会随发布自动迁移。

这些命令不连接生产数据库、不运行部署，也不验证操作者身份。由 CI 限制审批权限，提供可信身份、运行结果和只读构建，独立保存 `.appstruct/releases/` 下的审批包与结果文件。请勿在报告中放密钥或真实业务行。

迁移和应用发布作业的顺序见[部署](deployment.zh-CN.md)。
