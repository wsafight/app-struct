export type FilterOperator = "eq" | "ne" | "gt" | "gte" | "lt" | "lte" | "in" | "not_in" | "is_null" | "not_null" | "contains" | "starts_with" | "ends_with" | "json_contains" | "json_contained_by" | "json_key";
export type FilterExpression = { all: FilterExpression[] } | { any: FilterExpression[] } | { field: string; op: FilterOperator; values?: string[] };

export interface FilterQuery {
  q?: string;
  filters?: Record<string, string>;
  range_filters?: Record<string, { gte?: string; lte?: string }>;
  where?: FilterExpression;
}

export interface ListQuery extends FilterQuery {
  page?: number;
  page_size?: number;
  count?: "exact" | "bounded";
  sort?: string;
  fields?: string[];
}

export interface CursorListQuery extends FilterQuery {
  cursor?: string;
  limit?: number;
  direction?: "next" | "previous";
  sort?: string;
  fields?: string[];
}

export interface AggregateQuery extends FilterQuery {
  metrics?: string[];
  group_by?: string[];
  limit?: number;
  order?: "asc" | "desc";
  order_by?: "metric" | "group";
  time_bucket?: "day" | "week" | "month";
}

export interface ListResponse<T> {
  data: T[];
  meta: { page: number; page_size: number; total: number; total_exact?: boolean };
}

export interface CursorListResponse<T> {
  data: T[];
  meta: { limit: number; next_cursor: string | null; previous_cursor: string | null; has_more: boolean };
}

export interface AggregateRow { [key: string]: unknown; }

export interface AggregateResponse {
  data: AggregateRow[];
  meta: { metrics: string[]; group_by: string[]; limit: number; order: "asc" | "desc"; order_by?: "metric" | "group"; time_bucket?: "day" | "week" | "month" | null };
}

export interface FacetResponse { data: Record<string, { buckets: { value: unknown; count: number }[]; other_count: number }>; }
export interface FacetQuery extends FilterQuery { facet: string[]; limit?: number; }

function facetPath(path: string, query: FacetQuery): string {
  const params = new URLSearchParams();
  params.set("facet", query.facet.join(","));
  if (query.limit) params.set("limit", String(query.limit));
  appendFilterParams(params, query);
  return `${path}?${params}`;
}

function listPath(path: string, query: ListQuery | CursorListQuery): string {
  const params = new URLSearchParams();
  if ("page" in query && query.page) params.set("page", String(query.page));
  if ("page_size" in query && query.page_size) params.set("page_size", String(query.page_size));
  if ("count" in query && query.count) params.set("count", query.count);
  if ("sort" in query && query.sort) params.set("sort", query.sort);
  if ("cursor" in query && query.cursor) params.set("cursor", query.cursor);
  if ("limit" in query && query.limit) params.set("limit", String(query.limit));
  if ("direction" in query && query.direction) params.set("direction", query.direction);
  if (query.fields?.length) params.set("fields", query.fields.join(","));
  appendFilterParams(params, query);
  const search = params.toString();
  return search ? `${path}?${search}` : path;
}

function aggregatePath(path: string, query: AggregateQuery): string {
  const params = new URLSearchParams();
  if (query.metrics?.length) params.set("metrics", query.metrics.join(","));
  if (query.group_by?.length) params.set("group_by", query.group_by.join(","));
  if (query.limit) params.set("limit", String(query.limit));
  if (query.order) params.set("order", query.order);
  if (query.order_by) params.set("order_by", query.order_by);
  if (query.time_bucket) params.set("time_bucket", query.time_bucket);
  appendFilterParams(params, query);
  const search = params.toString();
  return search ? `${path}?${search}` : path;
}

function appendFilterParams(params: URLSearchParams, query: FilterQuery): void {
  if (query.q) params.set("q", query.q);
  if (query.where) params.set("where", JSON.stringify(query.where));
  for (const [key, value] of Object.entries(query.filters ?? {})) {
    if (value !== "") params.set(`filter[${key}]`, value);
  }
  for (const [key, range] of Object.entries(query.range_filters ?? {})) {
    if (range.gte) params.set(`filter[${key}][gte]`, range.gte);
    if (range.lte) params.set(`filter[${key}][lte]`, range.lte);
  }
}
