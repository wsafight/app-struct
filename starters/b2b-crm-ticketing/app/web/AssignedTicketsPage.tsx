import type { PageComponentProps } from "../../generated/web/src/generated/registry";
import { routes } from "../../generated/web/src/generated/routes";
import { useResourceListController } from "../../generated/web/src/controller";
import { Link, useSearchParams } from "../../generated/web/src/navigation";
import { useResourceActor, type ResourceDefinition } from "../../generated/web/src/resource";
import { WorkflowActions } from "../../generated/web/src/pages/WorkflowActions";

export function AssignedTicketsPage({ resources }: PageComponentProps) {
  const actor = useResourceActor();
  const tickets = resources.find((item) => item.id === "app::Ticket");
  if (!actor || !tickets) return null;
  return <AssignedList key={actor.id} resource={tickets} actorId={actor.id} />;
}

function AssignedList({resource, actorId}: {resource: ResourceDefinition; actorId: string}) {
  const [params, setParams] = useSearchParams();
  const requested = Number(params.get("page"));
  const page = Number.isSafeInteger(requested) && requested > 0 ? requested : 1;
  const list = useResourceListController(resource, {
    cacheKey: `assigned:${actorId}:${page}`,
    query: { filters: { assignee_id: actorId }, sort: "-created_at", page, page_size: 25 },
  });
  if (!list.canList) return null;
  if (list.loadError) return <button onClick={() => void list.refetch()}>Retry</button>;
  if (list.pending) return <main className="page" aria-busy="true">Loading tickets</main>;
  return <main className="page">
    <h1>Assigned to me ({list.total})</h1>
    {list.records.length === 0 && <p>No tickets assigned</p>}
    {list.records.map((record) => <div className="page-heading" key={String(record.id)}>
      <Link to={routes.Ticket.detail(String(record.id))}>{String(record.subject)}</Link>
      <span>{String(record.status)}</span>
      <WorkflowActions resource={resource} id={String(record.id)} />
    </div>)}
    {list.total > 25 && <nav className="row-actions">
      <button disabled={list.page <= 1} onClick={() => setParams(new URLSearchParams({page:String(list.page - 1)}))}>Previous</button>
      <span>{list.page} / {Math.ceil(list.total / 25)}</span>
      <button disabled={list.page * 25 >= list.total} onClick={() => setParams(new URLSearchParams({page:String(list.page + 1)}))}>Next</button>
    </nav>}
  </main>;
}
