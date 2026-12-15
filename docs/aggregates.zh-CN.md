# 聚合与趋势

## 聚合与分组

每个生成的资源都暴露一个有界报表端点：

```text
GET /api/tasks/_aggregate?metrics=count,sum:priority,avg:priority&group_by=project.status&limit=20
```

`metrics` 是逗号分隔列表。`count`（或 `count:*`）始终可用。标记为 `filterable: true` 的字段在为整数、bigint 或 decimal 值时可以使用 `sum` 和 `avg`；`min` 和 `max` 额外支持 string、enum、date 和 datetime 字段。`group_by` 接受除 JSON 以外的可过滤标量字段，以及 `project.status` 这类一跳 to-one 关联维度；每个请求最多使用一个关联维度。重复或不支持的指标和分组会作为无效查询失败。

```json
{
  "data": [
    {
      "group_project_status": "active",
      "count": 12,
      "sum_priority": 31,
      "avg_priority": 2.5833333333333335
    }
  ],
  "meta": {
    "metrics": ["count", "sum:priority", "avg:priority"],
    "group_by": ["project.status"],
    "limit": 20,
    "order": "desc"
  }
}
```

结果属性使用 `group_<field>` 和 `<metric>_<field>` 别名，关联维度中的点会转换为下划线。省略 `metrics` 参数时默认为 `count`。`limit` 默认为 100，必须介于 1 和 500 之间；它限制返回的分组数，而不是源行数。分组先按第一个指标排序（默认 `desc`，也可使用 `order=asc`），再按维度排序，因此 Top-N 结果是确定的。搜索、标量过滤器和一跳关系过滤器使用与列表查询相同的参数。源实体和分组目标实体都会应用列表权限、租户、软删除和字段读取规则，因此聚合不会泄露不可访问的数据。

生成的 TypeScript 客户端接受数组并将它们序列化为逗号分隔的传输格式：

```ts
const report = await taskApi.aggregate({
  metrics: ["count", "sum:priority"],
  group_by: ["project.status"],
  limit: 20,
  filters: { "project.status": "active" },
});
```

## 声明式资源图表

实体可以为生成的资源摘要声明经过校验的图表：

```yaml
entities:
  Task:
    charts:
      total_tasks:
        label: Total tasks
        type: kpi
        measure: count
      by_project_status:
        label: Tasks by project status
        type: horizontal_bar
        dimension: project.status
        measure: count
        limit: 20
```

当前支持 `kpi`、`bar`、`horizontal_bar` 和 `donut`。KPI 不使用维度；其他类型必须指定可过滤的标量字段或一跳 to-one 关联维度。指标沿用聚合端点的 `count`、`sum:<field>`、`avg:<field>`、`min:<field>` 和 `max:<field>` 契约。编译器会拒绝未知路径、更深层关联、不兼容指标、1-100 之外的上限，以及单个实体超过 20 个图表的配置。

## 时间分桶与趋势

`/_aggregate?metrics=count&group_by=created_at&time_bucket=month` 按月聚合。`time_bucket` 接受 day/week/month，要求分组中恰好一个本资源的可筛选 date/datetime 字段，并继续检查读权限。Datetime 使用 UTC，周从周一开始，返回 YYYY-MM-DD 周期起点。没有记录的周期不补零。

`order_by=metric|group` 选择指标或分组排序；普通查询默认指标降序，周期查询默认分组升序。组排序要求有分组，`order=asc|desc` 可以覆盖方向，仍受 500 组上限约束。

Web Summary 支持选择指标、分组、周期、图表及组数，配置写入 URL，可以随私有或团队视图保存。改变报表设置保留列表所在页；点击柱形、扇区或表格中的链接进入匹配记录的第一页。周期链接使用包含起点、排除下个周期起点的范围，并保留已有筛选。不能精确表示的大数聚合只展示精确值表格。

查看[资源查询](data-querying.zh-CN.md)中的筛选与字段权限规则。
