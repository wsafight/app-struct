import { formatNumber, t, valueColor, valueLabel } from "../../ui";
import {
  Bar,
  BarChart,
  Cell,
  CartesianGrid,
  Pie,
  PieChart,
  ResponsiveContainer,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import type { ChartType } from "../../resource";

interface ChartRow {
  dimension: string;
  value: number;
}

const chartColors = [
  "var(--color-accent)",
  "#547da1",
  "#bd965a",
  "#9d80ad",
  "#76996f",
  "#b86d76",
];

const tooltipStyle = {
  background: "var(--color-surface)",
  border: "1px solid var(--color-border)",
  borderRadius: 10,
  boxShadow: "0 8px 24px rgb(27 47 34 / 10%)",
  fontSize: 12,
};

/**
 * Bar and donut rendering for resource summaries.
 *
 * Split into its own module so `recharts` is only fetched when a summary panel is
 * actually expanded; the resource list loads without it.
 */
export function AggregateChart({
  type,
  rows: rawRows,
  resourceId,
  groupBy,
  metricLabel,
  groupLabel,
  onSelect,
  compact = false,
}: {
  type: ChartType;
  rows: ChartRow[];
  resourceId: string;
  groupBy: string;
  metricLabel: string;
  groupLabel: string;
  onSelect?(index: number): void;
  compact?: boolean;
}) {
  const rows = rawRows.map((row, index) => ({
    dimension: valueLabel(resourceId, groupBy, row.dimension),
    value: row.value,
    color: valueColor(row.dimension) ?? chartColors[index % chartColors.length],
  }));
  const height = compact
    ? 148
    : type === "horizontal_bar"
      ? Math.min(420, Math.max(220, rows.length * 38))
      : 300;
  const label = t("{0} by {1}", { 0: metricLabel, 1: groupLabel });
  if (type === "donut") {
    return (
      <div
        className="insights-chart insights-chart-donut"
        role="group"
        aria-label={label}
      >
        <ResponsiveContainer width="100%" height={height}>
          <PieChart accessibilityLayer>
            <Pie
              data={rows}
              dataKey="value"
              nameKey="dimension"
              innerRadius="60%"
              outerRadius="87%"
              paddingAngle={1}
              isAnimationActive={false}
              onClick={(_, index) => onSelect?.(index)}
            >
              {rows.map((row, index) => (
                <Cell key={`${row.dimension}-${index}`} fill={row.color} />
              ))}
            </Pie>
            <Tooltip
              contentStyle={tooltipStyle}
              formatter={(value) =>
                typeof value === "number"
                  ? formatNumber(value)
                  : String(value ?? "")
              }
            />
          </PieChart>
        </ResponsiveContainer>
        <div className="chart-legend" style={{ maxHeight: height }}>
          {rows.map((row, index) => (
            <button
              type="button"
              className="legend-entry"
              key={`${row.dimension}-${index}`}
              disabled={!onSelect}
              onClick={() => onSelect?.(index)}
            >
              <span style={{ background: row.color }} />
              <span>{row.dimension}</span>
              <b>{formatNumber(row.value)}</b>
            </button>
          ))}
        </div>
      </div>
    );
  }
  const horizontal = type === "horizontal_bar";
  return (
    <div
      className="insights-chart"
      style={{ height }}
      role="img"
      aria-label={label}
    >
      <ResponsiveContainer width="100%" height="100%">
        <BarChart
          data={rows}
          layout={horizontal ? "vertical" : "horizontal"}
          margin={{ top: 6, right: 10, bottom: 0, left: 0 }}
          accessibilityLayer
        >
          <CartesianGrid
            strokeDasharray="3 3"
            horizontal={!horizontal}
            vertical={horizontal}
          />
          {horizontal ? (
            <>
              <XAxis
                type="number"
                tickFormatter={(value: number) => formatNumber(value)}
                axisLine={false}
                tickLine={false}
                tick={{ fontSize: 12 }}
              />
              <YAxis
                dataKey="dimension"
                type="category"
                width={140}
                tick={{ fontSize: 12 }}
                axisLine={false}
                tickLine={false}
              />
            </>
          ) : (
            <>
              <XAxis
                dataKey="dimension"
                type="category"
                tick={{ fontSize: 12 }}
                axisLine={false}
                tickLine={false}
              />
              <YAxis
                type="number"
                width={36}
                tickFormatter={(value: number) => formatNumber(value)}
                axisLine={false}
                tickLine={false}
                tick={{ fontSize: 12 }}
              />
            </>
          )}
          <Tooltip
            contentStyle={tooltipStyle}
            formatter={(value) =>
              typeof value === "number"
                ? formatNumber(value)
                : String(value ?? "")
            }
            cursor={{ fill: "var(--color-surface-soft)" }}
          />
          <Bar
            maxBarSize={36}
            dataKey="value"
            name={metricLabel}
            fill="var(--color-accent)"
            radius={horizontal ? [0, 5, 5, 0] : [5, 5, 0, 0]}
            isAnimationActive={false}
            onClick={(_, index) => onSelect?.(index)}
          />
        </BarChart>
      </ResponsiveContainer>
    </div>
  );
}
