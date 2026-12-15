import { t } from "../../ui";
import type { RowSelectionState } from "@tanstack/react-table";
import { Check, RotateCcw, Trash2 } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { DialogFrame } from "../../components/Dialog";
import { toApiValue, valueError, type FormValue } from "../../field-values";
import type { BulkResult, ListQuery } from "../../generated/client";
import { currentTenantScope } from "../../query";
import { FieldControl } from "../ResourceForm";
import type {
  AccessActor,
  ResourceDefinition,
  ResourceInput,
  ResourceRecord,
} from "../../resource";
import { canAccessResource, canAccessRule, errorMessage } from "../../resource";
import { revisionMap } from "./revisions";

interface BulkActionOptions {
  query?: ListQuery;
  total?: number;
  scope?: string;
  resource: ResourceDefinition;
  records: ResourceRecord[];
  rowSelection: RowSelectionState;
  trashMode: boolean;
  actor: AccessActor | null;
  runChange: (operation: () => Promise<void>) => Promise<boolean>;
  onError: (message: string) => void;
}
interface Operation {
  keys: string[];
  scope: string;
  matched: number;
  skipped: Record<string,number>;
  kind: "update" | "delete" | "restore";
  ids: string[];
  patch?: ResourceInput;
  revisions: Record<string, number>;
}
interface Outcome {
  operation: Operation;
  result: BulkResult;
}

export function useBulkActions({
  query,
  total = 0,
  scope,
  resource,
  records,
  rowSelection,
  trashMode,
  actor,
  runChange,
  onError,
}: BulkActionOptions) {
  const selectionScope = JSON.stringify([resource.id, currentTenantScope(), actor?.id, actor?.roles, scope, rowSelection]);
  const [allScope, setAllScope] = useState<string>();
  const allMatching = allScope === selectionScope;
  const writableFields = useMemo(
    () =>
      resource.fields.filter((field) => {
        const moneySemantic =
          field.semantic?.kind === "money" ? field.semantic : undefined;
        return (
          !resource.aggregateOwner &&
          !field.readOnly &&
          !field.primaryKey &&
          !field.uiComponent &&
          canAccessRule(field.writeAccess ?? { mode: "public" }, actor) &&
          (!field.semantic ||
            (Boolean(moneySemantic) &&
              resource.fields.some(
                (companion) =>
                  companion.name === moneySemantic!.currencyField &&
                  !companion.readOnly &&
                  canAccessRule(
                    companion.writeAccess ?? { mode: "public" },
                    actor,
                  ),
              )))
        );
      }),
    [actor, resource],
  );
  const [bulkField, setBulkField] = useState(writableFields[0]?.name ?? "");
  const [bulkValue, setBulkValue] = useState<FormValue>(
    writableFields[0]?.kind === "boolean" ? false : "",
  );
  const [currency, setCurrency] = useState<FormValue>("");
  const [preview, setPreview] = useState<Operation | null>(null);
  const [outcome, setOutcome] = useState<Outcome | null>(null);
  const [working, setWorking] = useState(false);
  const selectedIds = useMemo(
    () =>
      Object.entries(rowSelection)
        .filter(([, selected]) => selected)
        .map(([id]) => id),
    [rowSelection],
  );
  const field = writableFields.find((field) => field.name === bulkField);
  const moneySemantic =
    field?.semantic?.kind === "money" ? field.semantic : undefined;
  const companion = moneySemantic
    ? resource.fields.find(
        (candidate) => candidate.name === moneySemantic.currencyField,
      )
    : undefined;
  const validationError = field ? valueError(bulkValue, field) : undefined;
  const currencyError = companion
    ? (valueError(currency, companion) ??
      (Boolean(bulkValue) !== Boolean(currency)
        ? t("Set or clear both the amount and currency.")
        : undefined))
    : undefined;
  const canUpdate = selectedIds.some((id) =>
    canAccessResource(
      resource,
      "update",
      actor,
      records.find((record) => String(record[resource.primaryKey]) === id),
    ),
  );
  const canDelete = selectedIds.some((id) =>
    canAccessResource(
      resource,
      "delete",
      actor,
      records.find((record) => String(record[resource.primaryKey]) === id),
    ),
  );

  useEffect(() => {
    if (!writableFields.some((field) => field.name === bulkField)) {
      setBulkField(writableFields[0]?.name ?? "");
      setBulkValue(writableFields[0]?.kind === "boolean" ? false : "");
      setCurrency("");
    }
  }, [bulkField, writableFields]);

  async function prepare(kind: Operation["kind"]) {
    if (!selectedIds.length || working) return;
    setWorking(true);
    try {
      const patch: ResourceInput = {};
      if (kind === "update") {
        if (!field) return;
        patch[field.name] = toApiValue(bulkValue, field);
        if (companion)
          patch[companion.name] = toApiValue(currency, companion);
      }
      const snapshot = allMatching && query && resource.api.bulkTargets && kind !== "restore"
        ? await resource.api.bulkTargets(query, kind, kind === "update" ? patch : undefined)
        : undefined;
      const ids = snapshot ? Object.keys(snapshot.versions) : [...selectedIds];
      setPreview({
        kind,
        keys: Array.from({length: Math.ceil(ids.length / 100)}, () => crypto.randomUUID()),
        scope: selectionScope,
        matched: snapshot?.matched ?? ids.length,
        skipped: snapshot?.skipped ?? {},
        ids,
        revisions: snapshot?.versions ?? revisionMap(records, resource.primaryKey, ids),
        ...(kind === "update" ? { patch } : {}),
      });
      setOutcome(null);
    } catch (error) {
      onError(errorMessage(error));
    } finally {
      setWorking(false);
    }
  }

  async function execute() {
    if (!preview || !preview.ids.length || working || preview.scope !== selectionScope) return;
    const operation = preview;
    const tenant = currentTenantScope();
    setWorking(true);
    try {
      const result: BulkResult = {succeeded: [], failed: []};
      const changed = await runChange(async () => {
        for (let start = 0; start < operation.ids.length; start += 100) {
          if (tenant !== currentTenantScope()) throw new Error(t("Organization changed"));
          const ids = operation.ids.slice(start, start + 100);
          const key = operation.keys[start / 100];
          const input = {ids, expected_revisions: Object.fromEntries(ids.map((id) => [id,operation.revisions[id]]))};
          const part = operation.kind === "update"
            ? await resource.api.bulkUpdate({...input, patch: operation.patch!}, key)
            : operation.kind === "restore" ? await resource.api.restore!(input) : await resource.api.bulkDelete(input, key);
          result.succeeded.push(...part.succeeded);
          result.failed.push(...part.failed);
        }
      });
      if (changed) {
        setOutcome({ operation, result });
        setAllScope(undefined);
        setPreview(null);
      }
    } catch (error) {
      onError(errorMessage(error));
    } finally {
      setWorking(false);
    }
  }

  async function reviewRetry() {
    if (!outcome || working) return;
    const ids = outcome.result.failed.map((failure) => failure.id);
    setWorking(true);
    try {
      // Refresh conflicts before asking the user to review a second write.
      const latest =
        outcome.operation.kind === "restore"
          ? records.filter((record) =>
              ids.includes(String(record[resource.primaryKey])),
            )
          : resource.api.lookup
            ? (await Promise.all(Array.from({length: Math.ceil(ids.length / 100)}, (_,index) => resource.api.lookup!(ids.slice(index * 100, index * 100 + 100))))).flat()
            : await Promise.all(ids.map((id) => resource.api.get(id)));
      if (latest.length !== ids.length)
        throw new Error(
          t(
            "Some failed records are no longer accessible. Refresh the list before retrying.",
          ),
        );
      setPreview({
        ...outcome.operation,
        scope: selectionScope,
        keys: Array.from({length: Math.ceil(ids.length / 100)}, () => crypto.randomUUID()),
        matched: ids.length,
        skipped: {},
        ids,
        revisions: revisionMap(latest, resource.primaryKey, ids),
      });
      setOutcome(null);
    } catch (error) {
      onError(errorMessage(error));
    } finally {
      setWorking(false);
    }
  }

  return {
    total,
    canSelectAll: !trashMode && Boolean(resource.api.bulkTargets && query) && selectedIds.length === records.length && total > records.length,
    allMatching,
    toggleAll: () => setAllScope(allMatching ? undefined : selectionScope),
    selectedIds,
    writableFields,
    field,
    companion,
    bulkField,
    bulkValue,
    currency,
    validationError,
    currencyError,
    canUpdate,
    canDelete,
    preview: preview?.scope === selectionScope ? preview : null,
    outcome,
    working,
    execute,
    reviewRetry,
    close: () => {
      if (!working) {
        setPreview(null);
        setOutcome(null);
      }
    },
    setBulkField: (name: string) => {
      setBulkField(name);
      setBulkValue(
        writableFields.find((field) => field.name === name)?.kind === "boolean"
          ? false
          : "",
      );
      setCurrency("");
    },
    setBulkValue,
    setCurrency,
    bulkDelete: () => prepare("delete"),
    restoreSelected: () => {
      if (resource.api.restore) prepare("restore");
    },
    bulkUpdate: () => prepare("update"),
    actionLabel: (kind: Operation["kind"]) =>
      kind === "update"
        ? t("Update")
        : kind === "restore"
          ? t("Restore")
          : trashMode
            ? t("Permanently delete")
            : resource.softDelete
              ? t("Move to trash")
              : t("Delete"),
  };
}

export function BulkToolbar({
  actions,
  trashMode,
  busy,
  resources,
}: {
  actions: ReturnType<typeof useBulkActions>;
  trashMode: boolean;
  busy: boolean;
  resources: ResourceDefinition[];
}) {
  const disabled = busy || actions.working;
  return (
    <>
      {actions.selectedIds.length > 0 && (
        <div className="bulk-toolbar">
          <strong>
            {actions.selectedIds.length} {t("selected on this page")}
          </strong>
          {actions.canSelectAll && <button className="secondary-button" type="button" disabled={disabled} onClick={actions.toggleAll}>
            {actions.allMatching ? t("Keep this page only") : t("Select all {0} matching records", {"0":actions.total})}
          </button>}
          {!trashMode &&
            actions.canUpdate &&
            actions.writableFields.length > 0 && (
              <>
                <select
                  aria-label={t("Field to update")}
                  value={actions.bulkField}
                  disabled={disabled}
                  onChange={(event) => actions.setBulkField(event.target.value)}
                >
                  {actions.writableFields.map((field) => (
                    <option key={field.name} value={field.name}>
                      {field.label}
                    </option>
                  ))}
                </select>
                {actions.field && (
                  <fieldset className="bulk-value" disabled={disabled}>
                    <FieldControl
                      idPrefix="bulk-"
                      field={actions.field}
                      resources={resources}
                      value={actions.bulkValue}
                      error={actions.validationError}
                      onBlur={() => undefined}
                      onChange={actions.setBulkValue}
                      companion={
                        actions.companion
                          ? {
                              field: actions.companion,
                              value: actions.currency,
                              error: actions.currencyError,
                              onBlur: () => undefined,
                              onChange: actions.setCurrency,
                            }
                          : undefined
                      }
                    />
                  </fieldset>
                )}
                <button
                  type="button"
                  className="secondary-button"
                  disabled={
                    disabled ||
                    Boolean(actions.validationError || actions.currencyError)
                  }
                  onClick={actions.bulkUpdate}
                >
                  <Check size={16} /> {t("Review update")}
                </button>
              </>
            )}
          {trashMode
            ? actions.canUpdate && (
                <button
                  type="button"
                  className="secondary-button"
                  disabled={disabled}
                  onClick={actions.restoreSelected}
                >
                  <RotateCcw size={16} /> {t("Restore")}
                </button>
              )
            : actions.canDelete && (
                <button
                  type="button"
                  className="icon-button danger"
                  disabled={disabled}
                  onClick={actions.bulkDelete}
                  title={t("Delete selected")}
                  aria-label={t("Delete selected")}
                >
                  <Trash2 size={16} />
                </button>
              )}
        </div>
      )}
      <DialogFrame
        open={Boolean(actions.preview || actions.outcome)}
        title={
          actions.preview
            ? t("Review bulk operation")
            : t("Bulk operation results")
        }
        onCancel={actions.close}
      >
        {actions.preview && (
          <>
            <p>{t("Matched")}: {actions.preview.matched} · {t("Eligible")}: {actions.preview.ids.length}</p>
            {Object.entries(actions.preview.skipped).filter(([,count]) => count > 0).map(([reason,count]) =>
              <p key={reason}>{reason === "unreadable" ? t("No read permission") : t("Not allowed or invalid")}: {count}</p>)}
            <p>
              {actions.actionLabel(actions.preview.kind)}{" "}
              {actions.preview.ids.length} {t("records.")}
            </p>
            {actions.preview.patch && (
              <dl className="bulk-patch">
                {Object.entries(actions.preview.patch).map(([name, value]) => (
                  <div key={name}>
                    <dt>{name}</dt>
                    <dd>
                      {value === null
                        ? t("Clear value")
                        : typeof value === "object"
                          ? JSON.stringify(value)
                          : String(value)}
                    </dd>
                  </div>
                ))}
              </dl>
            )}
            <details>
              <summary> {t("Selected records and revisions")}</summary>
              <ul>
                {actions.preview.ids.map((id) => (
                  <li key={id}>
                    {id} {t("· revision")}
                    {actions.preview!.revisions[id]}
                  </li>
                ))}
              </ul>
            </details>
            <div className="dialog-actions">
              <button
                type="button"
                className="secondary-button"
                disabled={disabled}
                onClick={actions.close}
              >
                {" "}
                {t("Cancel")}
              </button>
              <button
                type="button"
                className={
                  actions.preview.kind === "delete"
                    ? "danger-button"
                    : "primary-button"
                }
                disabled={disabled || !actions.preview.ids.length}
                onClick={() => void actions.execute()}
              >
                {disabled ? "Working..." : t("Confirm operation")}
              </button>
            </div>
          </>
        )}
        {actions.outcome && (
          <>
            <p role="status">
              {actions.outcome.result.succeeded.length} {t("succeeded ·")}{" "}
              {actions.outcome.result.failed.length} {t("failed")}
            </p>
            {actions.outcome.result.failed.length > 0 && (
              <div className="table-frame">
                <table>
                  <thead>
                    <tr>
                      <th> {t("Record")} </th>
                      <th>{t("Reason")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {actions.outcome.result.failed.map((failure) => (
                      <tr key={failure.id}>
                        <td>{failure.id}</td>
                        <td>
                          {errorMessage(failure)} ({failure.code})
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )}
            <div className="dialog-actions">
              <button
                type="button"
                className="secondary-button"
                disabled={disabled}
                onClick={actions.close}
              >
                {t("Close")}
              </button>
              {actions.outcome.result.failed.length > 0 && (
                <button
                  type="button"
                  className="primary-button"
                  disabled={disabled}
                  onClick={() => void actions.reviewRetry()}
                >
                  {t("Review retry for failed records")}
                </button>
              )}
            </div>
          </>
        )}
      </DialogFrame>
    </>
  );
}
