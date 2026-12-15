# Generated Resource Queries

## Pages and exact totals

Every successful list request returns the page and exact total from one read-only snapshot. Out-of-range page numbers return the last available page, or page one for empty results. List endpoints reject `cursor`, `limit`, `direction` and `count`.

```text
GET /api/tasks/?page=2&page_size=25&sort=-created_at&filter[status]=todo
```

```json
{
  "data": [],
  "meta": { "page": 1, "page_size": 25, "total": 0 }
}
```

`page` starts at 1 and must be between 1 and 10,000. `page_size` defaults to 25 and must be between
1 and 100. Search terms are matched as literal substrings; `%`, `_`, and `\` are escaped before the
SQL `LIKE` pattern is applied. Declared sorts are applied in order and the primary key is appended
when needed to keep the ordering deterministic.

## Advanced filters and projection

The `where` parameter is a JSON tree, URL-encoded in requests. Each leaf contains a public field
name, an operator and textual values. Combine leaves with `all` (AND) or `any` (OR):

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

Operators include `eq`, `ne`, `gt`, `gte`, `lt`, `lte`, `in`, `not_in`, `is_null`, `not_null`,
`contains`, `starts_with`, and `ends_with`. JSON fields declared `filterable: true` also support
`json_contains` (`@>`), `json_contained_by` (`<@`) and `json_key` (`?`). JSON values are encoded as
JSON text inside the `values` array; `json_key` accepts a key name. JSON fields cannot be sorted.
Null operators accept no values. IN operators accept one to 100 values; other operators require one.
Trees are limited to eight levels, 64 nodes, 100 total values and 16 KiB. sift-query checks field
types and operators before SQL generation, and values are bound as parameters. Every leaf must be
filterable and readable. Relation paths remain available through the existing `filter[...]` syntax.

`fields=id,title,status` restricts SQL projection and response properties. Ordering fields are
fetched internally when necessary, without adding them to the response. Unknown, duplicate or
unreadable requested fields fail. Without `fields`, all readable fields are returned. The generated
table requests visible columns together with the key, revision and workflow state. List
client rows use `Partial<Model>` because projected properties may be absent; OpenAPI reflects this.

## Facet counts

`GET /api/tasks/_facets?facet=status,priority&limit=10` returns Top-N value counts for one to five
filterable, readable scalar fields. JSON is excluded. `limit` defaults to 10 and ranges from one to
20. Search, ordinary filters and `where` use the same scope as the list. Counts use a single
repeatable-read snapshot, include null values and order by count descending, then value ascending.
Bigint and decimal bucket values retain their string representation.

```json
{ "data": { "status": {
  "buckets": [{ "value": "todo", "count": 12 }],
  "other_count": 3
} } }
```

`other_count` counts rows outside the returned buckets. Generated enum and boolean filters show
these counts. The TypeScript API exposes `taskApi.facets({ facet: ["status"], where: ... })`.

The nested AND/OR editor preserves saved trees, locates input errors and enforces 8 levels, 64 nodes and 100 values. Facet buckets toggle conditions, including null values. List projections include readable currency and owner dependencies; money CSV exports also include readable currencies.

## Relation filters

An outgoing relation can expose one-hop target filters when both the relation field and target
field declare `filterable: true`. For example, a filterable `Task.project` relation and filterable
`Project.status` field produce:

```text
GET /api/tasks/?filter[project.status]=active
GET /api/tasks/?filter[project.created_at][gte]=2026-01-01T00:00:00Z
```

Only generated filter paths published in OpenAPI are accepted. Unsupported parameters fail with an
invalid-query response. Relation filters are implemented as target-key subqueries. The target
entity's list access rule and tenant scope are applied inside each subquery before its value filter,
so result rows and exact totals cannot reveal inaccessible related records.

## Reverse relations and rolling time

On the account list, `filter[related.Ticket.account_id]=exists` checks a direct foreign key. Use `none` to find accounts without visible matches. Combine `filter[related.Ticket.account_id.status]=open` with `filter[related.Ticket.account_id.created_at]=last_168h` to require both conditions on the same ticket. The subquery respects list access, field visibility, tenant scope and soft deletion. Saved views recompute the window at request time. The tickets list also accepts `filter[created_at]=last_168h`.

## Field-level access

Fields may declare `access.read` and `access.write` rules. A missing field rule inherits the
entity's operation policy. Read rules are enforced after the row-level scope and before JSON
serialization, so a field that is not visible is omitted from list, detail, and write responses.
Write rules are checked after hooks run and before validation/persistence; submitting a field without
permission returns the same authorization error as the corresponding entity operation. The generated
Web manifest uses these rules to hide unauthorized columns and form controls, while the backend
remains authoritative.

```yaml
api_key:
  type: string
  required: false
  access:
    read: { role: admin }
    write: { role: admin }
```

## See also

- [Scalar values](scalar-values.md) for bigint, decimal, and datetime JSON
- [Saved views](saved-views.md) to persist list query state
- [Relation display](relation-display.md) for batched lookup labels
- [Aggregates and trends](aggregates.md) for grouped and time-based metrics
