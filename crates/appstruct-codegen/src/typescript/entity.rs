use crate::entity_api_name;
use appstruct_ir::{AppIr, EntityIr};

pub(super) fn client(ir: &AppIr, entity: &EntityIr) -> String {
    let variable = entity_api_name(ir, entity);
    let model = &entity.rust_name;
    let table = &entity.table_name;
    let path = format!("/api/{}/", entity.table_name);
    let collections = super::collections::client(entity, &path);
    let restore = if entity.views.soft_delete {
        format!(
            "  trash: (query: Pick<ListQuery, \"page\" | \"page_size\"> = {{}}, options: RequestOptions = {{}}) => request<ListResponse<{model}>>(listPath(\"{path}_trash\", query), options),\n  restore: (input: BulkDeleteRequest) => request<BulkResult>(\"{path}_restore\", {{ method: \"POST\", body: JSON.stringify(input) }}),\n"
        )
    } else {
        String::new()
    };
    let workflow = entity.workflow.as_ref().map_or_else(String::new, |workflow| {
        let arguments = workflow.transitions.iter().map(|transition| {
            let name = &transition.name;
            if let Some(input) = &transition.input {
                let ty = &ir.value_objects.iter().find(|value| value.id == *input)
                    .expect("validated workflow input").rust_name;
                format!("[action: {name:?}, input: {ty}]")
            } else {
                format!("[action: {name:?}]")
            }
        }).collect::<Vec<_>>().join(" | ");
        let typed = workflow
            .transitions
            .iter()
            .map(|transition| {
                let name = &transition.name;
                let endpoint = format!("${{member}}/_transitions/{name}");
                transition.input.as_ref().map_or_else(
                    || format!(
                        "  {name}: (id: string) => {{\n    const member = `{path}${{encodeURIComponent(id)}}`;\n    return request<{model}>(`{endpoint}`, {{ method: \"POST\", body: \"{{}}\" }}, member, true);\n  }},\n",
                    ),
                    |input| {
                        let input_type = ir
                            .value_objects
                            .iter()
                            .find(|value| value.id == *input)
                            .expect("IR validation guarantees workflow input exists")
                            .rust_name
                            .as_str();
                        format!(
                            "  {name}: (id: string, input: {input_type}) => {{\n    const member = `{path}${{encodeURIComponent(id)}}`;\n    return request<{model}>(`{endpoint}`, {{ method: \"POST\", body: JSON.stringify(input) }}, member, true);\n  }},\n",
                        )
                    },
                )
            })
            .collect::<String>();
        format!(
            "  transitions: (id: string, options: RequestOptions = {{}}) => {{\n    const member = `{path}${{encodeURIComponent(id)}}`;\n    return request<WorkflowCapabilities>(`${{member}}/_transitions`, options, member);\n  }},\n  transition: (id: string, ...args: {arguments}) => {{\n    const [action, input = {{}}] = args;\n    const member = `{path}${{encodeURIComponent(id)}}`;\n    return request<{model}>(`${{member}}/_transitions/${{encodeURIComponent(action)}}`, {{ method: \"POST\", body: JSON.stringify(input) }}, member, true);\n  }},\n{typed}",
        )
    });
    format!(
        r#"export const {variable} = {{
  list: (query: ListQuery = {{}}, options: RequestOptions = {{}}) => request<ListResponse<Partial<{model}>>>(listPath("{path}", query), options),
  lookup: (ids: string[], options: RequestOptions = {{}}) => request<{model}[]>("{path}_lookup?" + new URLSearchParams({{ ids: ids.join(",") }}), options),
  aggregate: (query: AggregateQuery = {{}}, options: RequestOptions = {{}}) =>
    request<AggregateResponse>(aggregatePath("{path}_aggregate", query), options),
  facets: (query: FacetQuery, options: RequestOptions = {{}}) => request<FacetResponse>(facetPath("{path}_facets", query), options),
  get: (id: string, options: RequestOptions = {{}}) => {{
    const member = `{path}${{encodeURIComponent(id)}}`;
    return request<{model}>(member, options, member);
  }},
  create: (input: Create{model}Input) =>
    request<{model}>("{path}", {{ method: "POST", body: JSON.stringify(input) }}),
  update: (id: string, input: Update{model}Input, options: {{ revision?: number }} = {{}}) => {{
    const member = `{path}${{encodeURIComponent(id)}}`;
    const headers = options.revision === undefined ? undefined : {{ "If-Match": `"rev-${{options.revision}}"` }};
    return request<{model}>(member, {{ method: "PATCH", headers, body: JSON.stringify(input) }}, member);
  }},
  remove: (id: string) => {{
    const member = `{path}${{encodeURIComponent(id)}}`;
    return request<void>(member, {{ method: "DELETE" }});
  }},
  bulkTargets: (query: FilterQuery, operation: "update" | "delete", patch?: Update{model}Input) => request<BulkTargets>(listPath("{path}_targets", query), {{ method: "POST", body: JSON.stringify({{operation, patch}}) }}),
  bulkUpdate: (input: BulkUpdateRequest<Update{model}Input>, key = crypto.randomUUID()) => request<BulkResult>("{path}_bulk", {{ method: "PATCH", headers: {{"Idempotency-Key": key}}, body: JSON.stringify(input) }}),
  bulkDelete: (input: BulkDeleteRequest, key = crypto.randomUUID()) => request<BulkResult>("{path}_bulk", {{ method: "DELETE", headers: {{"Idempotency-Key": key}}, body: JSON.stringify(input) }}),
  exportCsv: (query: Omit<ListQuery, "page" | "page_size"> = {{}}) => requestText(listPath("{path}_export.csv", query)),
  downloadCsv: (query: Omit<ListQuery, "page" | "page_size"> = {{}}) => downloadResourceCsv(listPath("{path}_export.csv", query), "{table}.csv"),
  importCsv: (csv: string, batch: string) => request<BulkResult>("{path}_import.csv", {{ method: "POST", headers: {{ "Content-Type": "text/csv", "Idempotency-Key": batch }}, body: csv }}),
  importResult: (batch: string) => request<BulkResult>("{path}_imports/" + encodeURIComponent(batch)),
{restore}{workflow}{collections}}};
"#
    )
}
