import { chinese } from "./ui-messages";
import { Boxes } from "lucide-react";
import { useRef, useState, type ReactNode } from "react";
import Decimal from "decimal.js";

const defaults = {
  workspace: "Workspace",
  resources: "Resources",
  tools: "Tools",
  apiTokens: "API tokens",
  account: "Account",
  files: "Files",
  administration: "Administration",
  auditLog: "Audit log",
  reports: "Reports",
  billing: "Billing",
  organization: "Organization",
  signOut: "Sign out",
  editRecord: "Edit {resource}",
  addRecord: "Add {resource}",
  loadingRecord: "Loading record",
  recordNotFound: "Record not found",
  cancel: "Cancel",
  save: "Save",
  saving: "Saving...",
  retry: "Retry",
  reloadLatest: "Reload latest",
} as const;

export type UIMessage = keyof typeof defaults;
export type ThemeColor =
  | "text"
  | "muted"
  | "surface"
  | "surface-soft"
  | "page"
  | "border"
  | "border-strong"
  | "accent"
  | "accent-hover"
  | "accent-soft"
  | "danger"
  | "danger-hover"
  | "danger-soft";

export interface ResourceLayout {
  columns?: string[];
  sort?: string;
  groups?: Record<string, string[]>;
  values?: Record<string, Record<string, string>>;
}

export function resourceLayout(id: string): ResourceLayout {
  return options.resources?.[id] ?? {};
}

export interface Appearance {
  colorScheme: "light" | "dark" | "system";
  palette: "emerald" | "ocean" | "plum";
  density: "comfortable" | "compact";
}

export interface AppUIOptions extends Partial<Appearance> {
  dashboardList?: { resource: string; title?: string };
  resources?: Record<string, ResourceLayout>;
  locale?: "en" | "zh-CN";
  /** Read-only timestamps use this zone; datetime-local inputs use the browser zone. */
  timeZone?: string;
  translations?: Record<string, string>;
  fieldLabels?: Record<string, Record<string, string>>;
  title?: string;
  logo?: { src: string; alt?: string };
  colors?: Partial<Record<ThemeColor, string>>;
  messages?: Partial<Record<UIMessage, string>>;
}

let options: AppUIOptions = {};
export function dashboardList() {
  return options.dashboardList;
}

export function valueLabel(resource: string, field: string, value: string) {
  const label = resourceLayout(resource).values?.[field]?.[value];
  return typeof label === "string" ? label : value;
}

export function valueColor(value: string): string | undefined {
  if (["open", "pending", "high"].includes(value)) return "#d68b1e";
  if (["in_progress", "normal", "qualified"].includes(value)) return "#4384d1";
  if (["true", "active", "resolved", "won", "completed"].includes(value))
    return "#17966a";
  if (["failed", "lost", "urgent", "escalated"].includes(value))
    return "#df5444";
  if (["awaiting_approval", "proposal"].includes(value)) return "#9762cf";
  if (["low", "closed", "false"].includes(value)) return "#8e9baa";
}

export function ValuePill({
  resource,
  field,
  value,
}: {
  resource: string;
  field: string;
  value: unknown;
}) {
  const label =
    typeof value === "boolean"
      ? value
        ? t("Yes")
        : t("No")
      : valueLabel(resource, field, String(value));
  return (
    <span className="value-pill" data-value={String(value)}>
      <span style={{ backgroundColor: valueColor(String(value)) }} />
      {label}
    </span>
  );
}
const dateFormatters = new Map<string, Intl.DateTimeFormat>();
const numberFormatters = new Map<string, Intl.NumberFormat>();
let removeThemeListener: (() => void) | undefined;
let appliedColors: ThemeColor[] = [];

/** Configure once in app/web/setup.ts, before the application starts. */
export function configureUI(next: AppUIOptions) {
  // Fail at setup time instead of throwing while rendering a table.
  new Intl.DateTimeFormat(next.locale ?? "en", { timeZone: next.timeZone });
  options = next;
  dateFormatters.clear();
  numberFormatters.clear();
  document.documentElement.lang = uiLocale();
  const root = document.documentElement;
  for (const name of appliedColors)
    root.style.removeProperty(`--color-${name}`);
  appliedColors = Object.keys(next.colors ?? {}) as ThemeColor[];
  for (const name of appliedColors) {
    root.style.setProperty(`--color-${name}`, next.colors![name]!);
  }
  if (next.title) document.title = next.title;
  applyAppearance(readAppearance());
}

const preferenceKey = "appstruct:appearance:v1";

function defaultAppearance(): Appearance {
  return {
    colorScheme: options.colorScheme ?? "light",
    palette: options.palette ?? "emerald",
    density: options.density ?? "comfortable",
  };
}

export function readAppearance(): Appearance {
  try {
    const saved = JSON.parse(
      window.localStorage.getItem(preferenceKey) ?? "null",
    );
    if (
      saved &&
      ["light", "dark", "system"].includes(saved.colorScheme) &&
      ["emerald", "ocean", "plum"].includes(saved.palette) &&
      ["comfortable", "compact"].includes(saved.density)
    ) {
      return {
        colorScheme: saved.colorScheme,
        palette: saved.palette,
        density: saved.density,
      };
    }
  } catch {
    return defaultAppearance();
  }
  return defaultAppearance();
}

export function saveAppearance(next?: Appearance) {
  const current = next ?? defaultAppearance();
  applyAppearance(current);
  try {
    if (next) window.localStorage.setItem(preferenceKey, JSON.stringify(next));
    else window.localStorage.removeItem(preferenceKey);
  } catch {
    return current;
  }
  return current;
}

function applyAppearance(next: Appearance) {
  const root = document.documentElement;
  root.dataset.palette = next.palette;
  root.dataset.density = next.density;
  removeThemeListener?.();
  removeThemeListener = undefined;
  if (next.colorScheme === "system" && window.matchMedia) {
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const update = () => {
      root.dataset.theme = media.matches ? "dark" : "light";
    };
    update();
    media.addEventListener("change", update);
    removeThemeListener = () => media.removeEventListener("change", update);
  } else {
    root.dataset.theme = next.colorScheme === "dark" ? "dark" : "light";
  }
}

if (typeof document !== "undefined") applyAppearance(readAppearance());

export function uiText(
  key: UIMessage,
  values: Record<string, string | number> = {},
): string {
  return (options.messages?.[key] ?? t(defaults[key])).replace(
    /\{(\w+)\}/g,
    (token, name: string) =>
      values[name] === undefined ? token : String(values[name]),
  );
}

export function AppBrand({ fallbackTitle }: { fallbackTitle: string }) {
  return (
    <>
      <span className="brand-mark">
        {options.logo ? (
          <img src={options.logo.src} alt={options.logo.alt ?? ""} />
        ) : (
          <Boxes size={21} aria-hidden />
        )}
      </span>
      <span>{options.title ?? fallbackTitle}</span>
    </>
  );
}

/** Resolve standard copy at render/validation time; never translate application data. */
export function t(
  source: string,
  values: Record<string, unknown> = {},
): string {
  return (
    options.translations?.[source] ??
    (uiLocale() === "zh-CN" ? chinese[source] : undefined) ??
    source
  ).replace(/\{(\w+)\}/g, (token, key: string) =>
    values[key] === undefined ? token : String(values[key]),
  );
}

export function uiLocale(): "en" | "zh-CN" {
  return options.locale ?? "en";
}
export function inputTimeZone(): string {
  return Intl.DateTimeFormat().resolvedOptions().timeZone;
}

export function formatDateTime(value: string | Date): string {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return String(value);
  return dateFormatter(false).format(date);
}

export function formatDate(value: string | Date): string {
  // Calendar dates have no time zone. Never shift a YYYY-MM-DD into another day.
  const calendar =
    typeof value === "string" && /^\d{4}-\d{2}-\d{2}$/.test(value);
  const date = new Date(calendar ? `${value}T00:00:00Z` : value);
  if (Number.isNaN(date.getTime())) return String(value);
  return dateFormatter(calendar, true).format(date);
}

export function formatNumber(
  value: string | number | bigint,
  settings: Intl.NumberFormatOptions = {},
): string {
  const key = JSON.stringify(settings);
  let formatter = numberFormatters.get(key);
  if (!formatter) {
    formatter = new Intl.NumberFormat(uiLocale(), {
      maximumFractionDigits: 28,
      ...settings,
    });
    if (numberFormatters.size >= 32) numberFormatters.clear();
    numberFormatters.set(key, formatter);
  }
  return formatter.format(value as number);
}

export function statusLabel(value: string): string {
  const labels: Record<string, string> = {
    todo: "To do",
    in_progress: "In progress",
    done: "Done",
    queued: "Queued",
    running: "Running",
    rendering: "Rendering",
    publishing: "Publishing",
    succeeded: "Completed",
    failed: "Failed",
    cancelled: "Cancelled",
    pending: "Pending review",
    approved: "Approved",
    rejected: "Rejected",
  };
  return t(labels[value] ?? value);
}

export function formatMinorMoney(value: string, currency: string): string {
  try {
    if (!/^-?\d+$/.test(value)) throw new Error("Invalid minor units");
    currency = currency.toUpperCase();
    const currencyDigits =
      new Intl.NumberFormat(uiLocale(), {
        style: "currency",
        currency,
      }).resolvedOptions().maximumFractionDigits ?? 2;
    const digits = ["ISK", "UGX"].includes(currency) ? 2 : currencyDigits;
    const ExactDecimal = Decimal.clone({
      precision: Math.max(20, value.length + 3),
    });
    return formatNumber(
      new ExactDecimal(value)
        .div(new ExactDecimal(10).pow(digits))
        .toFixed(digits),
      {
        style: "currency",
        currency,
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
      },
    );
  } catch {
    return t("{amount} {currency} (minor units)", {
      amount: value,
      currency: currency.toUpperCase(),
    });
  }
}

export function LoadingState({ label = t("Loading") }: { label?: string }) {
  return (
    <div className="loading-state" role="status" aria-label={label}>
      <span className="sr-only">{label}</span>
      <div aria-hidden="true" className="skeleton-line" />
      <div aria-hidden="true" className="skeleton-line" />
      <div aria-hidden="true" className="skeleton-line" />
    </div>
  );
}

export function EmptyState({
  title,
  description,
  children,
}: {
  title: string;
  description?: string;
  children?: ReactNode;
}) {
  return (
    <section className="empty-state">
      <h2>{title}</h2>
      {description && <p>{description}</p>}
      {children}
    </section>
  );
}

export function ActionFeedback({
  error,
  notice,
  onRetry,
}: {
  error?: string;
  notice?: string;
  onRetry?: () => void;
}) {
  return (
    <>
      {error && (
        <div className="alert" role="alert">
          <p>{error}</p>
          {onRetry && (
            <button
              type="button"
              className="secondary-button"
              onClick={onRetry}
            >
              {t("Try again")}
            </button>
          )}
        </div>
      )}
      {notice && (
        <p className="success-notice" role="status">
          {notice}
        </p>
      )}
    </>
  );
}

export function useActionFeedback(formatError: (reason: unknown) => string) {
  const active = useRef(new Set<string>());
  const [pending, setPending] = useState<ReadonlySet<string>>(new Set());
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");
  async function run(
    key: string,
    operation: () => Promise<unknown>,
    success = t("Changes saved"),
  ) {
    if (active.current.has(key)) return false;
    active.current.add(key);
    setPending(new Set(active.current));
    setError("");
    setNotice("");
    try {
      await operation();
      setNotice(success);
      return true;
    } catch (reason) {
      setError(formatError(reason));
      return false;
    } finally {
      active.current.delete(key);
      setPending(new Set(active.current));
    }
  }
  return { error, notice, run, isPending: (key: string) => pending.has(key) };
}

function dateFormatter(
  calendar: boolean,
  dateOnly = false,
): Intl.DateTimeFormat {
  const key = `${calendar}:${dateOnly}`;
  let formatter = dateFormatters.get(key);
  if (!formatter) {
    formatter = new Intl.DateTimeFormat(uiLocale(), {
      dateStyle: "medium",
      ...(dateOnly ? {} : { timeStyle: "medium" }),
      timeZone: calendar ? "UTC" : options.timeZone,
    });
    dateFormatters.set(key, formatter);
  }
  return formatter;
}

export function fieldLabel(
  entity: string,
  field: string,
  fallback: string,
): string {
  return options.fieldLabels?.[entity]?.[field] ?? fallback;
}
