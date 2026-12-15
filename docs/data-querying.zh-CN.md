# 生成的资源查询

## 页码与精确总数

每次成功查询返回同一只读快照下的当前页和精确总数。页码超出结果集时返回末页，空集返回第一页。列表不接受 `cursor`、`limit`、`direction` 或 `count`。

```text
GET /api/tasks/?page=2&page_size=25&sort=-created_at&filter[status]=todo
```

```json
{
  "data": [],
  "meta": { "page": 1, "page_size": 25, "total": 0 }
}
```

`page` 从 1 开始，必须介于 1 和 10,000 之间。`page_size` 默认为 25，必须介于 1 和 100 之间。搜索词按字面子串匹配；在应用 SQL `LIKE` 模式之前会转义 `%`、`_` 和 `\`。已声明的排序按顺序应用，并在需要时追加主键以保持排序确定性。

## 高级筛选与字段投影

`where` 参数是请求中经过 URL 编码的 JSON 树。每个条件使用公开字段名、操作符和文本值，通过 `all`（AND）或 `any`（OR）组合：

```ts
const page = await taskApi.list({
  where: { all: [
    { field: "status", op: "in", values: ["todo", "active"] },
    { any: [
      { field: "priority", op: "gte", values: ["3"] },
      { field: "priority", op: "is_null" },
    ] },
  ] },
  fields: ["id", "title", "status"],
});
```

支持 `eq`、`ne`、`gt`、`gte`、`lt`、`lte`、`in`、`not_in`、`is_null`、`not_null`、`contains`、`starts_with` 和 `ends_with`。声明 `filterable: true` 的 JSON 字段还支持 `json_contains`（`@>`）、`json_contained_by`（`<@`）和 `json_key`（`?`）。JSON 值使用 `values` 数组中的 JSON 文本；`json_key` 接受键名。JSON 字段不能排序。

空值操作符不接受值；IN 接受 1–100 个值，其余操作符要求一个值。筛选树最多 8 层、64 个节点、100 个值和 16 KiB。sift-query 校验类型和操作符，SQL 使用绑定参数。所有条件字段都必须可筛选且有读取权限；关系路径继续使用原有的 `filter[...]` 语法。

`fields=id,title,status` 限制数据库读取的列和响应属性。排序字段按需内部补充读取，不会因此出现在响应里。未知、重复或无权限的字段会被拒绝；省略 `fields` 时返回所有可读字段。管理表格请求可见列，同时补充主键、版本号和工作流状态。列表客户端使用 `Partial<Model>` 表示可能省略的属性，OpenAPI 同步反映这一契约。

## 筛选统计

`GET /api/tasks/_facets?facet=status,priority&limit=10` 返回 1–5 个可筛选、可读标量字段的 Top-N 分桶；不支持 JSON。`limit` 默认 10，范围为 1–20。搜索、普通筛选和 `where` 与列表使用相同的权限及租户范围。统计使用同一个 repeatable-read 快照，包含空值，先按数量降序再按值升序排列。bigint、decimal 分桶值保留字符串表示。

```json
{ "data": { "status": {
  "buckets": [{ "value": "todo", "count": 12 }],
  "other_count": 3
} } }
```

`other_count` 是返回分桶之外的行数。管理页面会显示枚举和布尔字段的统计。TypeScript API 提供 `taskApi.facets({ facet: ["status"], where: ... })`。

高级筛选编辑器支持最多 8 层、64 个节点和 100 个值的嵌套 AND/OR 条件，保留已保存的树结构，错误定位到条件。标量统计项可点击切换条件，包含空值桶。列表字段投影自动补充可读的币种和 owner 等显示/操作依赖，CSV 金额导出也补充可读币种列。

## 关系过滤器

当关系字段和目标字段都声明 `filterable: true` 时，出站关系可以暴露一跳目标过滤器。例如，可过滤的 `Task.project` 关系和可过滤的 `Project.status` 字段会产出：

```text
GET /api/tasks/?filter[project.status]=active
GET /api/tasks/?filter[project.created_at][gte]=2026-01-01T00:00:00Z
```

只接受 OpenAPI 中发布的生成过滤路径。不支持的参数会以 invalid-query 响应失败。关系过滤器实现为目标键子查询。目标实体的列表访问规则和租户范围会在其值过滤器之前应用于每个子查询内部，因此结果行和精确总数无法泄露不可访问的相关记录。

## 反向关联与滚动时间

客户列表的 `filter[related.Ticket.account_id]=exists` 只检查直接外键。改为 `none` 表示没有可见的匹配记录。可叠加 `filter[related.Ticket.account_id.status]=open` 与 `filter[related.Ticket.account_id.created_at]=last_168h`，条件作用于同一行。子资源列表权限、字段读取、租户和软删除条件都参与子查询。保存视图存储规则，每次请求按同一时间点重新计算最近 168 小时；工单列表也接受 `filter[created_at]=last_168h`。

## 字段级访问

字段可以声明 `access.read` 和 `access.write` 规则。缺失的字段规则继承实体的操作策略。读规则在行级范围之后、JSON 序列化之前强制执行，因此不可见的字段会从列表、详情和写入响应中省略。写规则在 hooks 运行之后、校验/持久化之前检查；提交没有权限的字段会返回与对应实体操作相同的授权错误。生成的 Web manifest 使用这些规则隐藏未授权的列和表单控件，而后端仍保持权威。

```yaml
api_key:
  type: string
  required: false
  access:
    read: { role: admin }
    write: { role: admin }
```

## 下一步

- [标量值](scalar-values.zh-CN.md)：bigint、decimal 与日期时间的 JSON 表示
- [保存视图](saved-views.zh-CN.md)：持久化列表查询状态
- [关系展示](relation-display.zh-CN.md)：批量 lookup 标签
- [聚合与趋势](aggregates.zh-CN.md)：按维度或时间段汇总数据
