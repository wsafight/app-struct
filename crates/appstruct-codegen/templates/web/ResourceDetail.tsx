import { resourceLayout, t } from "../ui";
import { useQueries } from "@tanstack/react-query";
import { resourceQueryKeys } from "../query";
import { useRealtimeResource } from "../realtime/useRealtimeResource";
import { filterParameters } from "./resource-list/report-query";
import { ArrowLeft, Download, Edit3 } from "lucide-react";
import { AsyncState } from "../components/AsyncState";
import { useResourceDetailController } from "../controller";
import { fileFieldApi } from "../generated/client";
import { Link, useParams, useSearchParams } from "../navigation";
import { RelationValue, recordLabel, useRelationRecords } from "../relations";
import type { ResourceDefinition } from "../resource";
import type { AppStructRegistry } from "../generated/registry";
import { AggregateEditor } from "./AggregateEditor";
import {
  canAccessRule,
  errorMessage,
  isSemanticCompanion,
  triggerDownload,
  useResourceActor,
} from "../resource";
import { FieldValue } from "./resource-list/ResourceTable";
import { WorkflowActions } from "./WorkflowActions";
__DETAIL_IMPORTS__;

export function ResourceDetail({
  resource,
  resources,
  registry,
}: {
  resource: ResourceDefinition;
  resources: ResourceDefinition[];
  registry?: AppStructRegistry;
}) {
  const { id } = useParams();
  const [searchParams] = useSearchParams();
  const actor = useResourceActor();
  const controller = useResourceDetailController(resource, id);
  const record = controller.record;
  const groups = Object.entries(resourceLayout(resource.id).groups ?? {});
  const remaining = resource.fields.filter((field) => !groups.some(([, names]) => names.includes(field.name)));
  if (remaining.length) groups.push(["", remaining.map((field) => field.name)]);
  const relations = useRelationRecords(
    resources,
    record ? [record] : [],
    resource.fields,
  );
  const relatedResources = id && record && controller.canRead
    ? resources.flatMap((candidate) => {
        if (
          candidate.id === resource.id ||
          !canAccessRule(candidate.access.list, actor)
        ) {
          return [];
        }
        return candidate.fields
          .filter(
            (field) =>
              field.relation === resource.id &&
              field.filterable &&
              canAccessRule(field.readAccess ?? { mode: "public" }, actor),
          )
          .flatMap((field) => {
            const status = candidate.fields.find((item) =>
              item.name === candidate.workflow?.field && item.filterable &&
              canAccessRule(item.readAccess ?? { mode: "public" }, actor),
            );
            const initial = candidate.workflow?.initial;
            const filters: Record<string, string> = { [field.name]: id };
            const views = [{ label: field.label, filters }];
            const path = `related.${candidate.name}.${field.name}`;
            if (searchParams.has(`filter[${path}]`)) {
              const matching = { ...filters };
              for (const item of candidate.fields) {
                const value = searchParams.get(`filter[${path}.${item.name}]`);
                if (value && item.name !== field.name && item.filterable) matching[item.name] = value;
              }
              if (Object.keys(matching).length > 1) views.push({ label: t("Matching"), filters: matching });
            }
            if (status && initial && !views.some((view) => view.filters[status.name] === initial && Object.keys(view.filters).length === 2)) views.push({
              label: initial, filters: { ...filters, [status.name]: initial },
            });
            return views.map(({label, filters}) => {
              const params = filterParameters(filters);
              return { candidate, filters, label, to: `/${candidate.slug}?${params}` };
            });
          });
      })
    : [];
  useRealtimeResource(relatedResources.map(({candidate}) => candidate));
  const totals = useQueries({
    queries: relatedResources.map(({candidate, filters, to}) => ({
      queryKey: [...resourceQueryKeys.lists(candidate.id), "related", to, actor?.id, actor?.roles],
      queryFn: async ({signal}: {signal: AbortSignal}) =>
        (await candidate.api.list({ filters, fields: [candidate.primaryKey], page_size: 1 }, {signal})).meta.total,
      staleTime: 0,
    })),
  });
  const visible = relatedResources.flatMap((related, index) => {
    const query = totals[index];
    return query.isSuccess ? [{...related, total: query.data}] : [];
  });

  if (!controller.canRead) {
    return (
      <main className="page">
        <div className="alert" role="alert">
          {t("You do not have permission to view this resource.")}{" "}
        </div>
      </main>
    );
  }

  return (
    <main className="page detail-page">
      <div className="page-heading">
        <div>
          <Link className="back-link" to={`/${resource.slug}`}>
            <ArrowLeft size={16} /> {resource.label}
          </Link>
          <h1>{record ? recordLabel(resource, record) : resource.label}</h1>
        </div>
        <div className="detail-actions">
          {id && record && <WorkflowActions id={id} resource={resource} subject={recordLabel(resource, record)} />}
          {id && controller.canUpdate && (
            <Link
              className="primary-button"
              to={`/${resource.slug}/${encodeURIComponent(id)}/edit`}
            >
              <Edit3 size={16} /> {t("Edit")}
            </Link>
          )}
        </div>
      </div>
      {controller.pending && (
        <AsyncState state="loading" message="Loading record" />
      )}
      {!controller.pending && controller.error && (
        <AsyncState
          state="error"
          message={errorMessage(controller.error)}
          onRetry={() => void controller.refetch()}
        />
      )}
      {!controller.pending && !controller.error && !record && (
        <AsyncState state="empty" message="Record not found" />
      )}
      {record && (
        <>
          {groups.map(([label, names]) => {
            const fields = names.flatMap((name) => resource.fields.filter((field) => field.name === name))
              .filter(
                (field) =>
                  !isSemanticCompanion(field, resource.fields) &&
                  canAccessRule(field.readAccess ?? { mode: "public" }, actor),
              );
            if (!fields.length) return null;
            return <section key={label}>
            {label && <h2>{label}</h2>}
            <dl className="detail-grid">
            {fields.map((field) => (
                <div key={field.name}>
                  <dt>{field.label}</dt>
                  <dd className={field.semantic ? "semantic-value" : undefined}>
                    {field.relation ? (
                      <RelationValue
                        field={field}
                        value={record[field.name]}
                        resources={resources}
                        records={relations}
                      />
                    ) : field.semantic?.kind === "file" &&
                      record[field.name] ? (
                      <span className="row-actions">
                        <code>{String(record[field.name])}</code>
                        <button
                          type="button"
                          className="secondary-button"
                          onClick={() => {
                            const fileId = String(record[field.name]);
                            void fileFieldApi
                              .download(fileId)
                              .then((blob) =>
                                triggerDownload(
                                  blob,
                                  `${field.name}-${fileId}`,
                                ),
                              );
                          }}
                        >
                          <Download size={14} /> {t("Download")}
                        </button>
                      </span>
                    ) : (
                      <FieldValue resource={resource} record={record} field={field} />
                    )}
                  </dd>
                </div>
              ))}
            </dl>
            </section>;
          })}
          {visible.length > 0 && (
            <section
              className="related-documents"
              aria-label={t("Related documents")}
            >
              <h2>{t("Related documents")}</h2>
              <div className="row-actions">
                {visible.map((related) => (
                  <Link
                    key={related.to}
                    className="secondary-button"
                    to={related.to}
                  >
                    {related.candidate.label} ({related.label}) · {related.total}
                  </Link>
                ))}
              </div>
            </section>
          )}
          {id &&
            resource.collections?.map((definition) => {
              const child = resources.find(
                (item) => item.id === definition.child,
              );
              return child ? (
                <AggregateEditor
                  key={`${id}:${definition.name}`}
                  parent={resource}
                  child={child}
                  definition={definition}
                  id={id}
                  resources={resources}
                  registry={registry}
                />
              ) : null;
            })}
          __DETAIL_EXTRAS__
        </>
      )}
    </main>
  );
}
