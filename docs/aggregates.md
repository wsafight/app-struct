# Aggregates and trends

## Aggregates and grouping

Each generated resource exposes a bounded reporting endpoint:

```text
GET /api/tasks/_aggregate?metrics=count,sum:priority,avg:priority&group_by=project.status&limit=20
```

`metrics` is a comma-separated list. `count` (or `count:*`) is always available. Fields marked
`filterable: true` can use `sum` and `avg` when they are integer, bigint, or decimal values; `min`
and `max` additionally support string, enum, date, and datetime fields. `group_by` accepts
filterable scalar fields other than JSON and one-hop to-one relation dimensions such as
`project.status`. At most one relation dimension is allowed per request. Duplicate or unsupported
metrics and groups fail as invalid queries.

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

Result properties use `group_<field>` and `<metric>_<field>` aliases; dots in relation dimensions
become underscores. An omitted `metrics` parameter defaults to `count`. `limit` defaults to 100 and
must be between 1 and 500; it bounds the number of returned groups, not source rows. Groups are
ordered by the first metric (`desc` by default, or `order=asc`) and then by their dimensions, so
Top-N results are deterministic. Search, scalar filters, and one-hop relation filters use the same
parameters as list queries. The source and grouped target entities both apply list access, tenant,
soft-delete, and field-read rules, so aggregates cannot reveal inaccessible data.

The generated TypeScript client accepts arrays and serializes them to the comma-separated wire
format:

```ts
const report = await taskApi.aggregate({
  metrics: ["count", "sum:priority"],
  group_by: ["project.status"],
  limit: 20,
  filters: { "project.status": "active" },
});
```

## Declarative resource charts

Entities can publish validated charts for the generated resource summary:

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

Supported types are `kpi`, `bar`, `horizontal_bar`, and `donut`. A KPI has no dimension; the other
types require a filterable scalar field or one-hop to-one relation dimension. Measures use the same
`count`, `sum:<field>`, `avg:<field>`, `min:<field>`, and `max:<field>` contract as the aggregate
endpoint. The compiler rejects unknown paths, deeper relation traversal, incompatible measures,
limits outside 1-100, and more than 20 charts per entity.

## Time buckets and trends

`/_aggregate?metrics=count&group_by=created_at&time_bucket=month` groups by month. The optional time_bucket accepts day/week/month and requires exactly one filterable local date/datetime group with readable access. Datetime uses UTC; weeks start on Monday. Bucket keys are YYYY-MM-DD start dates, and empty periods are omitted.

`order_by=metric|group` chooses metric or dimension order. Regular queries default to descending metric order, while time buckets default to ascending group order. Group ordering requires a dimension. The existing order parameter overrides direction, with the same 500-group bound.

Summary stores metric, dimension, period, chart and limit in the URL and saved views. Changes preserve the current list page. Chart clicks and accessible table links open matching records on page one, preserving existing filters and using half-open time ranges. Aggregates that cannot be represented precisely as chart numbers retain their exact table values.

See [resource queries](data-querying.md) for filters and field access.
