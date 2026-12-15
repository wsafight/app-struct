# 只读预览 PostgreSQL

## 选择可见字段

在应用项目之外，把 `APPSTRUCT_PREVIEW_URL` 设为专用只读账号的连接地址。假设 `public.tickets` 有可读主键 `id` 和字段 `subject`：

```bash
appstruct preview --table tickets --column id --column subject --save tickets.json
```

这一步检查权限和结构，不读取业务行。配置文件只保存 schema、表名和有序字段。仅支持有可读主键的普通表和分区表。

## 确认后查看数据

```bash
appstruct preview --open tickets.json --show-rows --page 1 --page-size 25
```

在终端输入 `yes` 后才会读取数据。这里执行的是数据库账号权限和 PostgreSQL RLS，不会调用应用 Policy。需要应用层授权的资源请在正式应用中查看。不要把真实行传给 Agent。

## 导入结构草稿

按[已有 PostgreSQL](existing-database.zh-CN.md)创建项目并配置 `DATABASE_URL`。在项目目录中指定要导入的表：

```bash
appstruct --format json db pull --table accounts --table tickets
```

命令在本地生成 `spec/imported.yaml`，不会改源库。指定表不可访问时会中止。`review.facts` 描述目录结构；`requires_confirmation` 列出待确认的关系含义、租户和权限；`unknown` 记录未建模部分。

保留草稿末尾的 `# appstruct.catalog:` 元数据行。再次传入相同选表参数，加 `--diff` 或 `--check` 可对比结构，不覆盖草稿，也不比较手写权限和标签。摘要没有行数据或默认值表达式，不能替代完整迁移预检。
