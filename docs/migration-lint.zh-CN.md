# 迁移检查

在接受或应用迁移前运行此只读检查。它从不写入迁移、快照或数据库状态。

```bash
appstruct migrate lint
appstruct migrate lint --deny-warnings --format json
```

该命令会编译当前 App Spec，并与 `.appstruct/schema.snapshot.json` 比较，然后报告稳定的问题码：

| 代码 | 含义 |
| --- | --- |
| `AS4201` | 破坏性 Schema 或数据变更 |
| `AS4202` | 现有表上的操作可能锁行 |
| `AS4203` | 需要人工审查 SQL 的操作 |
| `AS4204` | 未提供默认值或回填的非空列新增 |

错误会以非零退出码结束。提供 `--deny-warnings` 时，警告也会升级为错误。

## 租户策略与旧快照

新表在同一迁移中创建租户策略。给存量表开启 RLS 需要评估锁表风险，移除策略属于破坏性变更，均不会自动执行。

旧项目的 `.appstruct/schema.snapshot.json` 可能已经包含 `rls_tables`，但实际迁移没有对应 SQL。请对已部署的数据库执行 `appstruct migrate status`；`migrate plan` 只比较快照。若其他结构一致，仅缺少策略，请执行 `appstruct generate`，核对 `generated/database/0001_initial.sql` 中对应表的 RLS 语句。新建顺序编号的迁移，保留最近一次迁移的当前快照校验指令，只加入缺失的语句，不要重放整个初始脚本或修改已执行的迁移。已有策略内容不一致时应单独审核。先在预发布库验证，再执行 `appstruct migrate apply` 和 `appstruct migrate status`。

## 下一步

- [升级](upgrading.zh-CN.md)：升级计划含破坏性变更时
- [部署](deployment.zh-CN.md)：生产环境的 `migrate status` / `migrate apply`
- [Schema 索引](schema-indexes.zh-CN.md)：添加索引可能触发锁表警告
