import { useQuery, useQueryClient } from "@tanstack/react-query";
import { ArrowRight, Plus, RefreshCw } from "lucide-react";
import { AsyncState } from "../components/AsyncState";
import { useResourceListController } from "../controller";
import { FieldValue } from "../pages/resource-list/ResourceTable";
import { resolveVisibleFields } from "../pages/resource-list/ViewOptions";
import { RelationValue, useRelationRecords } from "../relations";
import { useRealtimeResource } from "../realtime/useRealtimeResource";
import {
  filterParameters,
  reportDrilldown,
} from "../pages/resource-list/report-query";
import { lazy, Suspense, useState } from "react";
import type { AggregateQuery } from "../generated/client";
import { resources } from "../generated/resources";
import { Link, useNavigate } from "../navigation";
import {
  aggregateChartRows,
  aggregateGroupKey,
  aggregateGroupOptions,
  aggregateMetricOptions,
} from "../pages/resource-list/ResourceInsights";
import { resourceQueryKeys } from "../query";
import {
  canAccessResource,
  canAccessRule,
  errorMessage,
  listProjectionFields,
  type ChartDefinition,
  type ResourceDefinition,
  useResourceActor,
} from "../resource";
import { dashboardList, formatNumber, resourceLayout, t } from "../ui";

const AggregateChart = lazy(() =>
  import("../pages/resource-list/AggregateChart").then((module) => ({
    default: module.AggregateChart,
  })),
);

interface DashboardWidgetConfig {
  id: string;
  title?: string | null;
  entityId: string;
  chart: string;
  filters: Record<string, string>;
  span: number;
}

interface DashboardConfig {
  title: string;
  widgets: DashboardWidgetConfig[];
}

const dashboardConfig: DashboardConfig = __DASHBOARD_CONFIG__;

export function DashboardPage() {
  const actor = useResourceActor();
  const client = useQueryClient();
  const [refreshing, setRefreshing] = useState(false);
  const list = dashboardList();
  const listed = resources.find(
    (resource) =>
      resource.id === list?.resource &&
      canAccessResource(resource, "list", actor),
  );
  const visibleWidgets = dashboardConfig.widgets
    .map((widget) => {
      const resource = resources.find((item) => item.id === widget.entityId);
      const chart = resource?.charts?.find(
        (item) => item.name === widget.chart,
      );
      if (!resource || !chart || !canAccessResource(resource, "list", actor))
        return null;
      if (
        !Object.keys(widget.filters).every((name) =>
          resource.fields.some(
            (field) =>
              field.name === name &&
              canAccessRule(field.readAccess ?? { mode: "public" }, actor),
          ),
        )
      )
        return null;
      return { widget, resource, chart };
    })
    .filter(
      (
        item,
      ): item is {
        widget: DashboardWidgetConfig;
        resource: ResourceDefinition;
        chart: ChartDefinition;
      } => item !== null,
    );

  const observed = [
    ...new Set([
      ...visibleWidgets.map(({ resource }) => resource),
      ...(listed ? [listed] : []),
    ]),
  ];
  useRealtimeResource(observed);
  async function refresh() {
    setRefreshing(true);
    try {
      await Promise.all(
        observed.map((resource) =>
          client.invalidateQueries({
            queryKey: resourceQueryKeys.all(resource.id),
          }),
        ),
      );
    } finally {
      setRefreshing(false);
    }
  }
  return (
    <main className="page dashboard-page">
      <header className="page-heading">
        <h1>{t(dashboardConfig.title)}</h1>
        {observed.length > 0 && (
          <button
            type="button"
            className="icon-button"
            title={t("Refresh")}
            aria-label={t("Refresh")}
            disabled={refreshing}
            onClick={() => void refresh()}
          >
            <RefreshCw size={16} />
          </button>
        )}
      </header>
      {visibleWidgets.length === 0 ? (
        !listed && (
          <div className="empty">
            {t("No dashboard widgets are available.")}
          </div>
        )
      ) : (
        <section
          className="dashboard-grid"
          aria-label={t(dashboardConfig.title)}
        >
          {visibleWidgets.map(({ widget, resource, chart }) => (
            <DashboardWidgetCard
              key={widget.id}
              widget={widget}
              resource={resource}
              chart={chart}
            />
          ))}
        </section>
      )}
      {listed && <DashboardList resource={listed} title={list?.title} />}
    </main>
  );
}

function DashboardList({
  resource,
  title,
}: {
  resource: ResourceDefinition;
  title?: string;
}) {
  const actor = useResourceActor();
  const layout = resourceLayout(resource.id);
  const available = resource.fields.filter(
    (field) =>
      field.kind !== "json" &&
      canAccessRule(field.readAccess ?? { mode: "public" }, actor),
  );
  const order =
    layout.columns ?? (resource.displayField ? [resource.displayField] : []);
  const rank = (name: string) =>
    order.includes(name) ? order.indexOf(name) : order.length;
  available.sort((left, right) => rank(left.name) - rank(right.name));
  const fields = resolveVisibleFields(
    available,
    layout.columns?.join(",") ?? null,
  );
  const controller = useResourceListController(resource, {
    cacheKey: "dashboard",
    query: {
      page: 1,
      page_size: 8,
      sort: layout.sort,
      fields: listProjectionFields(resource, fields, actor),
    },
  });
  const relations = useRelationRecords(resources, controller.records, fields);
  const path = `/${resource.slug}`;
  return (
    <section className="dashboard-list">
      <header className="page-heading">
        <h2>{title ? t(title) : resource.label}</h2>
        <div className="toolbar">
          <Link className="secondary-button" to={path}>
            {t("View all records")} <ArrowRight size={15} />
          </Link>
          {canAccessResource(resource, "create", actor) && (
            <Link className="primary-button" to={`${path}/new`}>
              <Plus size={16} />
              {t("Add")}
            </Link>
          )}
        </div>
      </header>
      {controller.pending ? (
        <AsyncState state="loading" message="Loading records" />
      ) : controller.loadError ? (
        <AsyncState
          state="error"
          message={errorMessage(controller.loadError)}
          onRetry={() => void controller.refetch()}
        />
      ) : controller.records.length === 0 ? (
        <AsyncState state="empty" message={t("No records yet")} />
      ) : (
        <div className="table-frame record-table">
          <table aria-busy={controller.fetching}>
            <thead>
              <tr>
                {fields.map((field) => (
                  <th key={field.name}>{field.label}</th>
                ))}
              </tr>
            </thead>
            <tbody>
              {controller.records.map((record) => {
                const id = String(record[resource.primaryKey]);
                const canRead = canAccessResource(
                  resource,
                  "read",
                  actor,
                  record,
                );
                return (
                  <tr key={id}>
                    {fields.map((field, index) => {
                      const content = (
                        <FieldValue
                          resource={resource}
                          record={record}
                          field={field}
                        />
                      );
                      return (
                        <td
                          key={field.name}
                          data-label={field.label}
                          data-display={index === 0 || undefined}
                        >
                          {field.relation ? (
                            <RelationValue
                              field={field}
                              value={record[field.name]}
                              resources={resources}
                              records={relations}
                            />
                          ) : index === 0 && canRead ? (
                            <Link to={`${path}/${encodeURIComponent(id)}`}>
                              {content}
                            </Link>
                          ) : (
                            content
                          )}
                        </td>
                      );
                    })}
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
      {!controller.pending && !controller.loadError && controller.total > 0 && (
        <p className="muted">
          {t("{0} records", { 0: formatNumber(controller.total) })}
        </p>
      )}
    </section>
  );
}

function DashboardWidgetCard({
  widget,
  resource,
  chart,
}: {
  widget: DashboardWidgetConfig;
  resource: ResourceDefinition;
  chart: ChartDefinition;
}) {
  const actor = useResourceActor();
  const navigate = useNavigate();
  const metrics = aggregateMetricOptions(resource.fields);
  const groups = aggregateGroupOptions(resource.fields, resources, actor);
  const groupBy = chart.dimension ?? "";
  const metric = chart.measure;
  const aggregateQuery: AggregateQuery = {
    filters: widget.filters,
    metrics: [metric],
    group_by: groupBy ? [groupBy] : undefined,
    limit: chart.limit,
    order_by: "metric",
    order: "desc",
  };
  const aggregate = useQuery({
    queryKey: resourceQueryKeys.aggregate(
      resource.id,
      JSON.stringify([aggregateQuery, actor?.id, actor?.roles]),
    ),
    queryFn: ({ signal }) => resource.api.aggregate(aggregateQuery, { signal }),
  });
  const metricLabel =
    metrics.find((option) => option.value === metric)?.label ?? metric;
  const groupLabel =
    groups.find((option) => option.value === groupBy)?.label ?? groupBy;
  const metricKey = metric === "count" ? "count" : metric.replace(":", "_");
  const aggregateRows = aggregate.data?.data ?? [];
  const chartRows = groupBy
    ? aggregateChartRows(aggregateRows, groupBy, metricKey)
    : null;
  const span = Math.min(12, Math.max(1, widget.span || 6));
  const parameters = filterParameters(widget.filters);
  const detailPath = `/${resource.slug}${parameters.size ? `?${parameters}` : ""}`;

  return (
    <article
      className="dashboard-widget"
      style={{ gridColumn: `span ${span}` }}
    >
      <div className="dashboard-widget-header">
        <h2>{t(widget.title ?? chart.label)}</h2>
        {groupBy && (
          <Link
            to={detailPath}
            title={t("View details")}
            aria-label={t("View details")}
          >
            <ArrowRight size={16} />
          </Link>
        )}
      </div>
      {aggregate.isPending && (
        <div className="empty">{t("Loading summary...")}</div>
      )}
      {aggregate.error && (
        <div className="alert" role="alert">
          {errorMessage(aggregate.error)}
        </div>
      )}
      {!aggregate.isPending &&
        !aggregate.error &&
        (!groupBy || chart.type === "kpi") && (
          <div className="insight-value">
            <Link to={detailPath}>
              <strong>
                {formatWidgetValue(aggregateRows[0]?.[metricKey])}
              </strong>
            </Link>
            <Link to={detailPath}>
              {t("View details")} <ArrowRight size={15} />
            </Link>
          </div>
        )}
      {!aggregate.isPending &&
        !aggregate.error &&
        groupBy &&
        chart.type !== "kpi" && (
          <>
            {chartRows && chartRows.length > 0 ? (
              <Suspense
                fallback={<div className="empty">{t("Loading chart...")}</div>}
              >
                <AggregateChart
                  type={chart.type}
                  compact
                  rows={chartRows}
                  resourceId={resource.id}
                  groupBy={groupBy}
                  metricLabel={metricLabel}
                  groupLabel={groupLabel}
                  onSelect={(index) => {
                    const next = reportDrilldown(
                      parameters,
                      groupBy,
                      aggregateRows[index]?.[aggregateGroupKey(groupBy)],
                    );
                    if (next !== undefined)
                      void navigate(`/${resource.slug}?${next}`);
                  }}
                />
              </Suspense>
            ) : (
              <div className="empty">{t("No summary data")}</div>
            )}
          </>
        )}
    </article>
  );
}

function formatWidgetValue(value: unknown): string {
  if (value === null || value === undefined) return "-";
  return typeof value === "number"
    ? formatNumber(value, { maximumFractionDigits: 4 })
    : String(value);
}
