import { useQuery } from "@tanstack/react-query";
import { RefreshCw } from "lucide-react";
import { useRealtimeResource } from "../realtime/useRealtimeResource";
import { filterParameters, reportDrilldown } from "../pages/resource-list/report-query";
import { lazy, Suspense } from "react";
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
  type ChartDefinition,
  type ResourceDefinition,
  useResourceActor,
} from "../resource";
import { formatNumber, t } from "../ui";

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
  const visibleWidgets = dashboardConfig.widgets
    .map((widget) => {
      const resource = resources.find((item) => item.id === widget.entityId);
      const chart = resource?.charts?.find((item) => item.name === widget.chart);
      if (!resource || !chart || !canAccessResource(resource, "list", actor))
        return null;
      if (!Object.keys(widget.filters).every((name) => resource.fields.some((field) =>
        field.name === name && canAccessRule(field.readAccess ?? {mode:"public"}, actor),
      ))) return null;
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

  useRealtimeResource(visibleWidgets.map(({resource}) => resource));
  return (
    <main className="page">
      <header className="page-header">
        <div>
          <h1>{t(dashboardConfig.title)}</h1>
          <p className="muted">
            {t("Live metrics across your authorized resources.")}
          </p>
        </div>
      </header>
      {visibleWidgets.length === 0 ? (
        <div className="empty">{t("No dashboard widgets are available.")}</div>
      ) : (
        <section className="dashboard-grid" aria-label={t(dashboardConfig.title)}>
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
    </main>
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
  const detailPath = `/${resource.slug}?${parameters}`;

  return (
    <article
      className="dashboard-widget"
      style={{ gridColumn: `span ${span}` }}
    >
      <div className="dashboard-widget-header">
        <div>
          <h2>{t(widget.title ?? chart.label)}</h2>
          <span className="muted">{resource.label}</span>
        </div>
        <button type="button" title={t("Refresh")} aria-label={t("Refresh")} disabled={aggregate.isFetching} onClick={() => void aggregate.refetch()}>
          <RefreshCw size={17} />
        </button>
        <Link to={detailPath}>{t("View details")}</Link>
      </div>
      {aggregate.isPending && (
        <div className="empty">{t("Loading summary...")}</div>
      )}
      {aggregate.error && (
        <div className="alert" role="alert">
          {errorMessage(aggregate.error)}
        </div>
      )}
      {!aggregate.isPending && !aggregate.error && (!groupBy || chart.type === "kpi") && (
        <div className="insight-value">
          <span>{metricLabel}</span>
          <Link to={detailPath}><strong>{formatWidgetValue(aggregateRows[0]?.[metricKey])}</strong></Link>
        </div>
      )}
      {!aggregate.isPending && !aggregate.error && groupBy && chart.type !== "kpi" && (
        <>
          {chartRows && chartRows.length > 0 ? (
            <Suspense
              fallback={<div className="empty">{t("Loading chart...")}</div>}
            >
              <AggregateChart
                type={chart.type}
                rows={chartRows}
                metricLabel={metricLabel}
                groupLabel={groupLabel}
                onSelect={(index) => {
                  const next = reportDrilldown(parameters, groupBy, aggregateRows[index]?.[aggregateGroupKey(groupBy)]);
                  if (next !== undefined) void navigate(`/${resource.slug}?${next}`);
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
