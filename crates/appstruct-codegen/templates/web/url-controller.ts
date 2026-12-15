import { useMemo } from "react";
import { resourceLayout } from "./ui";
import type { FilterExpression } from "./generated/client";
import { useSearchParams, validateResourceSearch } from "./navigation";
import {
  canAccessRule,
  useResourceActor,
  type FieldDefinition,
  type ResourceDefinition,
} from "./resource";

export function parseResourceQuery(
  resource: ResourceDefinition,
  fields: FieldDefinition[],
  parameters: URLSearchParams,
) {
  const search = validateResourceSearch(Object.fromEntries(parameters));
  const pageSize = search.page_size ?? 25;
  const sort = search.sort ?? resourceLayout(resource.id).sort ?? "";
  const trashMode = resource.softDelete && search.trash === "1";
  const page = search.page ?? 1;
  const filters = buildResourceFilterQuery(fields, parameters);
  return {
    page,
    pageSize,
    sort,
    trashMode,
    query: {
          page,
          page_size: pageSize,
          sort: sort || undefined,
          q: search.q || undefined,
          ...filters,
        },
  };
}

export function useResourceUrlController(resource: ResourceDefinition) {
  const actor = useResourceActor();
  const [searchParams, setSearchParams] = useSearchParams();
  const filterFields = useMemo(
    () =>
      resource.fields.filter(
        (field) =>
          field.filterable &&
          canAccessRule(field.readAccess ?? { mode: "public" }, actor),
      ),
    [actor, resource],
  );
  const state = parseResourceQuery(resource, filterFields, searchParams);
  function updateParam(name: string, value?: string, replace = false) {
    setSearchParams(
      (current) => {
        const next = new URLSearchParams(current);
        if (value) next.set(name, value);
        else next.delete(name);
        if (name !== "page") {
          next.delete("page");
        }
        return next;
      },
      { replace },
    );
  }
  return {
    ...state,
    searchParams,
    setSearchParams,
    filterFields,
    updateParam,
    updateParams(
      values: Record<string, string | undefined>,
      resetPagination = true,
    ) {
      setSearchParams((current) => {
        const next = new URLSearchParams(current);
        Object.entries(values).forEach(([name, value]) => {
          if (value) next.set(name, value);
          else next.delete(name);
        });
        if (resetPagination) {
          next.delete("page");
        }
        return next;
      });
    },
    queryString: searchParams.toString(),
  };
}

export function parseFilterExpression(
  raw: string | null,
): FilterExpression | undefined {
  if (!raw) return undefined;
  try {
    return JSON.parse(raw) as FilterExpression;
  } catch {
    return undefined;
  }
}

export function buildResourceFilterQuery(
  fields: FieldDefinition[],
  searchParams: URLSearchParams,
) {
  return {
    where: parseFilterExpression(searchParams.get("where")),
    filters: Object.fromEntries([
      ...Array.from(searchParams).flatMap(([key, value]) => {
        const match = /^filter\[(related\.\w+\.\w+(?:\.\w+)?)\]$/.exec(key);
        return match ? [[match[1], value]] : [];
      }),
      ...fields.map((field) => [
        field.name,
        searchParams.get(`filter[${field.name}]`) ?? "",
      ]),
    ]),
    range_filters: Object.fromEntries(
      fields.filter(supportsRange).map((field) => [
        field.name,
        {
          gte: searchParams.get(`filter[${field.name}][gte]`) ?? "",
          lte: searchParams.get(`filter[${field.name}][lte]`) ?? "",
        },
      ]),
    ),
  };
}

export function supportsRange(field: FieldDefinition): boolean {
  return ["integer", "bigint", "decimal", "date", "datetime"].includes(
    field.kind,
  );
}
