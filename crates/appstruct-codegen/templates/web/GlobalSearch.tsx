import { useQueries } from "@tanstack/react-query";
import { Search } from "lucide-react";
import { useEffect, useState } from "react";
import { DialogFrame } from "./Dialog";
import { detailPath, listPath } from "../generated/routes";
import { Link } from "../navigation";
import { resourceQueryKeys } from "../query";
import { recordLabel } from "../relations";
import {
  canAccessResource,
  canAccessRule,
  useResourceActor,
  type ResourceDefinition,
} from "../resource";
import { t } from "../ui";

export function GlobalSearch({
  resources,
}: {
  resources: readonly ResourceDefinition[];
}) {
  const actor = useResourceActor();
  const [open, setOpen] = useState(false);
  const [term, setTerm] = useState("");
  const [query, setQuery] = useState("");
  const targets = resources.filter(
    (item) =>
      item.api.lookup &&
      canAccessResource(item, "list", actor) &&
      canAccessResource(item, "read", actor) &&
      item.fields.some(
        (field) =>
          field.searchable &&
          canAccessRule(field.readAccess ?? { mode: "public" }, actor),
      ),
  );
  const groups = useQueries({
    queries: targets.map((item) => ({
      queryKey: [
        ...resourceQueryKeys.lists(item.id),
        "search",
        actor?.id,
        actor?.roles,
        query,
      ],
      enabled: open && Boolean(query),
      staleTime: 0,
      queryFn: async ({ signal }: { signal: AbortSignal }) => {
        const result = await item.api.list(
          { q: query, page_size: 5, fields: [item.primaryKey] },
          { signal },
        );
        const ids = result.data.map((record) =>
          String(record[item.primaryKey]),
        );
        const rows = ids.length ? await item.api.lookup!(ids, { signal }) : [];
        return rows.filter((row) =>
          canAccessResource(item, "read", actor, row),
        );
      },
    })),
  });
  useEffect(() => {
    if (!targets.length) return;
    function shortcut(event: KeyboardEvent) {
      if (
        !(event.metaKey || event.ctrlKey) ||
        event.key.toLowerCase() !== "k" ||
        document.querySelector("dialog[open]")
      )
        return;
      event.preventDefault();
      setOpen(true);
    }
    window.addEventListener("keydown", shortcut);
    return () => window.removeEventListener("keydown", shortcut);
  }, [targets.length]);
  if (!targets.length) return null;
  function close() {
    setOpen(false);
    setTerm("");
    setQuery("");
  }
  return (
    <>
      <button
        type="button"
        className="global-search"
        title={t("Search resources")}
        aria-label={t("Search resources")}
        aria-keyshortcuts="Control+k Meta+k"
        onClick={() => setOpen(true)}
      >
        <Search size={16} />
        <span>{t("Search resources")}</span>
      </button>
      <DialogFrame open={open} title={t("Search resources")} onCancel={close}>
        <form
          className="search-control"
          role="search"
          onSubmit={(event) => {
            event.preventDefault();
            setQuery(term.trim());
          }}
        >
          <input
            type="search"
            value={term}
            aria-label={t("Search resources")}
            onChange={(event) => {
              setTerm(event.target.value);
              setQuery("");
            }}
          />
          <button
            type="submit"
            className="icon-button"
            disabled={!term.trim()}
            aria-label={t("Search")}
          >
            <Search size={16} />
          </button>
        </form>
        {query && groups.some((group) => group.isFetching) && (
          <p role="status">{t("Loading")}</p>
        )}
        {query &&
          groups.every((group) => group.isSuccess && !group.data.length) && (
            <p>{t("No results")}</p>
          )}
        {query &&
          groups.map((group, index) => {
            const item = targets[index];
            if (group.isError)
              return (
                <button
                  key={item.id}
                  type="button"
                  onClick={() => void group.refetch()}
                >
                  {t("Retry")} · {item.label}
                </button>
              );
            if (!group.data?.length || group.isFetching) return null;
            return (
              <section className="search-results" key={item.id}>
                <h3>{item.label}</h3>
                <ul>
                  {group.data.map((row) => {
                    const id = String(row[item.primaryKey]);
                    return (
                      <li key={id}>
                        <Link onClick={close} to={detailPath(item.slug, id)}>
                          {recordLabel(item, row)}
                        </Link>
                      </li>
                    );
                  })}
                </ul>
                <Link
                  onClick={close}
                  to={listPath(item.slug, new URLSearchParams({ q: query }))}
                >
                  {t("All results")}
                </Link>
              </section>
            );
          })}
      </DialogFrame>
    </>
  );
}
