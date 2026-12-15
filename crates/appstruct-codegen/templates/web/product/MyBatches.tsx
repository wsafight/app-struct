import { useQuery } from "@tanstack/react-query";
import { ChevronLeft, ChevronRight, RefreshCw } from "lucide-react";
import { useState } from "react";
import { myBatches } from "../generated/client";
import { currentTenantScope } from "../query";
import { useResourceActor, errorMessage } from "../resource";
import { formatDateTime, t } from "../ui";

export function MyBatches() {
  const actor = useResourceActor();
  const [requested, setRequested] = useState(1);
  const query = useQuery({
    queryKey: ["my-batches", currentTenantScope(), actor?.id, requested],
    queryFn: ({signal}) => myBatches(requested, signal),
    staleTime: 0,
    enabled: Boolean(actor),
  });
  if (!actor) return null;
  const page = query.data?.meta.page ?? 1;
  return <section>
    <div className="page-heading">
      <h2>{t("Bulk operations and imports")}</h2>
      <button type="button" className="icon-button" title={t("Refresh")} disabled={query.isFetching} onClick={() => void query.refetch()}><RefreshCw size={16} /></button>
    </div>
    {query.isPending && <p role="status">{t("Loading")}</p>}
    {query.isError && <p role="alert">{errorMessage(query.error)}</p>}
    {query.isSuccess && <>
      {query.data.meta.total === 0 ? <p>{t("No batches yet")}</p> : <div className="table-frame">
        <table><thead><tr><th>{t("Created at")}</th><th>{t("Resource")}</th><th>{t("Operation")}</th><th>{t("Succeeded")}</th><th>{t("Failed")}</th></tr></thead>
        <tbody>{query.data.data.map((batch) => <tr key={`${batch.resource}:${batch.batch_id}`}>
          <td title={batch.batch_id}>{formatDateTime(batch.created_at)}</td><td>{batch.resource}</td><td>{batch.operation}</td><td>{batch.succeeded}</td><td>{batch.failed}</td>
        </tr>)}</tbody></table>
      </div>}
      <div className="pagination">
        <span>{t("Total")}: {query.data.meta.total}</span>
        <button type="button" className="icon-button" title={t("Previous page")} disabled={page === 1} onClick={() => setRequested(page - 1)}><ChevronLeft size={16}/></button>
        <input type="number" key={page} aria-label={t("Go to page")} min={1} max={Math.max(1,Math.ceil(query.data.meta.total / 25))} defaultValue={page} disabled={!query.data.meta.total} onKeyDown={(event) => {
          const next = event.currentTarget.valueAsNumber;
          if (event.key === "Enter" && event.currentTarget.validity.valid && Number.isInteger(next)) setRequested(next);
        }} />
        <span>/ {Math.max(1,Math.ceil(query.data.meta.total / 25))}</span>
        <button type="button" className="icon-button" title={t("Next page")} disabled={page * 25 >= query.data.meta.total} onClick={() => setRequested(page + 1)}><ChevronRight size={16}/></button>
      </div>
    </>}
  </section>;
}
