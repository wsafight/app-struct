# CLI 命令速查

在项目根目录运行 `appstruct`。从其他目录调用时用 `--project` 指定项目。命令参数以当前安装版本的帮助为准：

```bash
appstruct --version
appstruct --help
appstruct db pull --help
```

## 检查和比较

| 命令 | 用途 |
| --- | --- |
| `appstruct doctor` | 检查工具链、数据库连接和待应用迁移 |
| `appstruct check --deny-warnings` | 检查声明和扩展符号，遇到警告也失败 |
| `appstruct context Ticket.close` | 定位业务对象、声明位置和直接依赖 |
| `appstruct plan --baseline ../baseline --format json` | 与独立基线项目比较并列出验证场景 |
| `appstruct generate --check` | 检查生成物漂移，不覆盖文件 |
| `appstruct migrate plan` | 对比快照并预览 SQL |
| `appstruct migrate lint --deny-warnings` | 在接受迁移前检查风险 |

`plan` 比较项目，`migrate plan` 比较数据库结构。两者都不会应用迁移。授权变化还要做[权限预览](access-preview.zh-CN.md)和[运行时验证](agent-workflow.zh-CN.md)。

## 创建和生成

| 命令 | 影响 |
| --- | --- |
| `appstruct init notes --template minimal` | 创建项目目录，见[模板选择](create-project.zh-CN.md) |
| `appstruct db pull --review` | 读取数据库元数据，确认后写入本地草稿 |
| `appstruct generate` | 按声明更新编译器管理的产物 |
| `appstruct dev` | 根据项目配置启动开发服务，托管模式可启动 PostgreSQL 和处理迁移 |
| `appstruct build` | 构建生产产物和发布清单 |

## 数据库与发布

执行前确认 `DATABASE_URL` 指向预期数据库。进程环境变量优先于 `.env`。

- `appstruct migrate dev --accept` 创建开发迁移和快照。已配置数据库连接时还会应用迁移，不能当作只读预览。
- `appstruct migrate baseline` 只比较结构。加 `--accept` 会写入基线文件和数据库历史，不执行初始建表 SQL。参见[已有数据库](existing-database.zh-CN.md)。
- `appstruct migrate status` 查看历史，`appstruct migrate apply` 执行待应用迁移。
- `appstruct deploy verify` 校验构建清单，不能代替[发布审查和审批](release-review.zh-CN.md)。
