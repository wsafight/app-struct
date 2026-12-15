use crate::{entity_api_name, generated_header};
use appstruct_ir::{
    AccessRuleIr, AppIr, ChartDimensionIr, ChartIr, ChartKindIr, ChartMeasureIr, EntityId,
    EntityIr, FieldIr, FieldSemanticIr, FieldTypeIr, GeneratedValueIr, ValueFieldIr, ValueObjectIr,
};
use std::collections::HashMap;
use std::fmt::Write;

struct IrIndex<'ir> {
    entities_by_id: HashMap<&'ir EntityId, &'ir EntityIr>,
    value_objects_by_id: HashMap<&'ir str, &'ir ValueObjectIr>,
}

impl<'ir> IrIndex<'ir> {
    fn new(ir: &'ir AppIr) -> Self {
        Self {
            entities_by_id: ir
                .entities
                .iter()
                .map(|entity| (&entity.id, entity))
                .collect(),
            value_objects_by_id: ir
                .value_objects
                .iter()
                .map(|value| (value.id.as_str(), value))
                .collect(),
        }
    }
}

pub(super) fn source(ir: &AppIr) -> String {
    let index = IrIndex::new(ir);
    let imports = ir
        .entities
        .iter()
        .map(|entity| {
            format!(
                "import {{ {} }} from \"./client\";",
                entity_api_name(ir, entity)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let resources = ir
        .entities
        .iter()
        .map(|entity| resource_source(ir, &index, entity))
        .collect::<Vec<_>>()
        .join(",\n");
    format!(
        "{}import {{ fieldLabel }} from \"../ui\";\nimport type {{ AccessRule, ResourceApi, ResourceDefinition }} from \"../resource\";\n{}\n\nexport const resources: ResourceDefinition[] = [\n{}\n];\n\nexport const auditAccess: AccessRule = {};\n",
        generated_header("//"),
        imports,
        indent(&resources, 2),
        audit_access_source(ir),
    )
}

fn resource_source(ir: &AppIr, index: &IrIndex<'_>, entity: &EntityIr) -> String {
    let fields_by_id: HashMap<_, _> = entity
        .fields
        .iter()
        .map(|field| (&field.id, field))
        .collect();
    let fields = entity
        .fields
        .iter()
        .filter(|field| {
            !matches!(
                field.generated,
                Some(GeneratedValueIr::Revision | GeneratedValueIr::Tenant)
            )
        })
        .map(|field| field_source(&fields_by_id, entity, field))
        .collect::<Vec<_>>()
        .join(",\n");
    let primary_key = entity
        .fields
        .iter()
        .find(|field| field.primary_key)
        .map_or("id", |field| field.rust_name.as_str());
    let api = entity_api_name(ir, entity);
    let mut workflow = workflow_source(index, entity);
    if let Some(parent) = ir.entities.iter().find(|parent| {
        parent
            .views
            .aggregates
            .iter()
            .any(|aggregate| aggregate.child == entity.id)
    }) {
        writeln!(workflow, "  aggregateOwner: {:?},", parent.id.0).unwrap();
    }
    if !entity.views.aggregates.is_empty() {
        let collections = entity.views.aggregates.iter().map(|aggregate| {
            let child = index.entities_by_id.get(&aggregate.child).expect("validated child");
            let relation = &child.fields.iter().find(|field| field.id == aggregate.relation).expect("validated relation").rust_name;
            serde_json::json!({ "name": aggregate.name, "child": aggregate.child.0, "relation": relation, "maxItems": aggregate.max_items, "states": aggregate.states })
        }).collect::<Vec<_>>();
        writeln!(
            workflow,
            "  collections: {},",
            serde_json::to_string(&collections).unwrap()
        )
        .unwrap();
    }
    if !entity.views.charts.is_empty() {
        let charts = entity
            .views
            .charts
            .iter()
            .map(|chart| chart_source(index, entity, chart))
            .collect::<Vec<_>>();
        writeln!(
            workflow,
            "  charts: {},",
            serde_json::to_string(&charts).expect("chart definitions are serializable")
        )
        .unwrap();
    }
    if let Some(field) = entity
        .views
        .display_field
        .as_ref()
        .and_then(|id| fields_by_id.get(id).copied())
    {
        writeln!(workflow, "  displayField: {:?},", field.rust_name).unwrap();
    }
    let activity = activity_source(ir, entity);
    format!(
        "{{\n  id: {:?},\n  name: {:?},\n  eventPrefix: {:?},\n  label: {:?},\n  slug: {:?},\n  primaryKey: {:?},\n  softDelete: {},\n  access: {},\n  fields: [\n{}\n  ],\n{}{}  api: {} as unknown as ResourceApi,\n}}",
        entity.id.0,
        entity.rust_name,
        event_prefix(entity),
        entity.label,
        entity.table_name,
        primary_key,
        entity.views.soft_delete,
        serde_json::to_string(&entity.access).expect("access IR is serializable"),
        indent(&fields, 4),
        workflow,
        activity,
        api,
    )
}

fn chart_source(index: &IrIndex<'_>, entity: &EntityIr, chart: &ChartIr) -> serde_json::Value {
    let dimension = chart
        .dimension
        .as_ref()
        .map(|dimension| chart_dimension(index, entity, dimension));
    let measure = match &chart.measure {
        ChartMeasureIr::Count => "count".to_owned(),
        ChartMeasureIr::Sum { field } => format!("sum:{}", chart_field(entity, field).rust_name),
        ChartMeasureIr::Avg { field } => format!("avg:{}", chart_field(entity, field).rust_name),
        ChartMeasureIr::Min { field } => format!("min:{}", chart_field(entity, field).rust_name),
        ChartMeasureIr::Max { field } => format!("max:{}", chart_field(entity, field).rust_name),
    };
    let kind = match chart.kind {
        ChartKindIr::Kpi => "kpi",
        ChartKindIr::Bar => "bar",
        ChartKindIr::HorizontalBar => "horizontal_bar",
        ChartKindIr::Donut => "donut",
    };
    let mut value = serde_json::json!({
        "name": chart.name,
        "label": chart.label,
        "type": kind,
        "measure": measure,
        "limit": chart.limit,
    });
    if let Some(dimension) = dimension {
        value["dimension"] = serde_json::Value::String(dimension);
    }
    value
}

fn chart_dimension(index: &IrIndex<'_>, entity: &EntityIr, dimension: &ChartDimensionIr) -> String {
    match dimension {
        ChartDimensionIr::Field { field } => chart_field(entity, field).rust_name.clone(),
        ChartDimensionIr::RelationField { relation, field } => {
            let relation = chart_field(entity, relation);
            let FieldTypeIr::Relation { target } = &relation.ty else {
                unreachable!("validated chart relation dimension")
            };
            let target = index
                .entities_by_id
                .get(target)
                .expect("validated chart relation target");
            let field = chart_field(target, field);
            format!("{}.{}", relation.api_name, field.rust_name)
        }
    }
}

fn chart_field<'entity>(entity: &'entity EntityIr, id: &appstruct_ir::FieldId) -> &'entity FieldIr {
    entity
        .fields
        .iter()
        .find(|field| field.id == *id)
        .expect("validated chart field")
}

fn activity_source(ir: &AppIr, entity: &EntityIr) -> String {
    ir.activity
        .resource_for_entity(&entity.id)
        .map(|_| {
            format!(
                "  activity: {{ maxCommentBytes: {}, attachments: {}, adminRoles: {:?} }},\n",
                ir.activity.max_comment_bytes, ir.activity.attachments, ir.activity.admin_roles,
            )
        })
        .unwrap_or_default()
}

fn workflow_source(index: &IrIndex<'_>, entity: &EntityIr) -> String {
    let Some(workflow) = &entity.workflow else {
        return String::new();
    };
    let transitions = workflow
        .transitions
        .iter()
        .map(|transition| {
            let mut properties = vec![
                format!("name: {:?}", transition.name),
                format!("label: {:?}", humanize(&transition.name)),
                format!("to: {:?}", transition.to),
            ];
            if let Some(input) = &transition.input {
                let value = index
                    .value_objects_by_id
                    .get(input.as_str())
                    .expect("IR validation guarantees workflow input exists");
                let fields = value
                    .fields
                    .iter()
                    .map(value_field_source)
                    .collect::<Vec<_>>()
                    .join(", ");
                properties.push(format!(
                    "input: {{ name: {:?}, fields: [{fields}] }}",
                    value.rust_name,
                ));
            }
            format!("{{ {} }}", properties.join(", "))
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "  workflow: {{ field: {:?}, initial: {:?}, transitions: [{transitions}] }},\n",
        entity
            .workflow_field()
            .expect("IR validation guarantees workflow field exists")
            .rust_name,
        workflow.initial,
    )
}

fn value_field_source(field: &ValueFieldIr) -> String {
    let mut properties = vec![
        format!("name: {:?}", field.rust_name),
        format!("label: {:?}", humanize(&field.rust_name)),
        format!("kind: {:?}", field_kind(&field.ty)),
        format!("required: {}", field.required),
    ];
    if let FieldTypeIr::Enum { values } = &field.ty {
        properties.push(format!("values: {values:?}"));
    }
    if let FieldTypeIr::Relation { target } = &field.ty {
        properties.push(format!("relation: {:?}", target.0));
    }
    format!("{{ {} }}", properties.join(", "))
}

fn event_prefix(entity: &EntityIr) -> String {
    let mut output = String::new();
    for (index, character) in entity.rust_name.chars().enumerate() {
        if character.is_ascii_uppercase() {
            if index > 0 {
                output.push('_');
            }
            output.push(character.to_ascii_lowercase());
        } else {
            output.push(character);
        }
    }
    output
}

fn audit_access_source(ir: &AppIr) -> String {
    let rules = ir
        .audit
        .reader_roles
        .iter()
        .map(|role| AccessRuleIr::Role { role: role.clone() })
        .collect::<Vec<_>>();
    let rule = match rules.as_slice() {
        [rule] => rule.clone(),
        _ => AccessRuleIr::Any { rules },
    };
    serde_json::to_string(&rule).expect("access IR is serializable")
}

fn field_source<'entity>(
    fields_by_id: &HashMap<&appstruct_ir::FieldId, &'entity FieldIr>,
    entity: &EntityIr,
    field: &'entity FieldIr,
) -> String {
    let entity_field =
        |id: &appstruct_ir::FieldId| fields_by_id.get(id).copied().expect("validated field");
    let mut properties = vec![
        format!("name: {:?}", field.rust_name),
        format!("apiName: {:?}", field.api_name),
        format!(
            "get label() {{ return fieldLabel({:?}, {:?}, {:?}); }}",
            entity.id.0,
            field.api_name,
            humanize(&field.api_name)
        ),
        format!("kind: {:?}", field_kind(&field.ty)),
        format!("required: {}", !field.nullable && field.default.is_none()),
        format!(
            "readOnly: {}",
            field.generated.is_some() || entity.is_workflow_field(field)
        ),
        format!("primaryKey: {}", field.primary_key),
        format!(
            "searchable: {}",
            field.capabilities.searchable && field.mask.is_none()
        ),
        format!("filterable: {}", field.capabilities.filterable),
        format!("sortable: {}", field.capabilities.sortable),
    ];
    if let FieldTypeIr::Enum { values } = &field.ty {
        properties.push(format!("values: {values:?}"));
    }
    if let FieldTypeIr::Relation { target } = &field.ty {
        properties.push(format!("relation: {:?}", target.0));
    }
    if let Some(limit) = field.validation.min_length {
        properties.push(format!("minLength: {limit}"));
    }
    if let Some(limit) = field.validation.max_length {
        properties.push(format!("maxLength: {limit}"));
    }
    if let Some(rule) = &field.validation.required_when {
        let source = entity_field(&rule.field);
        properties.push(format!(
            "requiredWhen: {{field: {:?}, equals: {}}}",
            source.rust_name,
            serde_json::to_string(&rule.equals).expect("serializable condition")
        ));
    }
    if let Some(id) = &field.validation.greater_than {
        let source = entity_field(id);
        properties.push(format!("greaterThan: {:?}", source.rust_name));
    }
    if let Some(minimum) = &field.validation.minimum {
        properties.push(format!("minimum: {minimum:?}"));
    }
    if let Some(maximum) = &field.validation.maximum {
        properties.push(format!("maximum: {maximum:?}"));
    }
    if let Some(component) = &field.ui_component {
        properties.push(format!("uiComponent: {component:?}"));
    }
    match &field.ui_semantic {
        Some(FieldSemanticIr::Money {
            currency_field,
            fraction_digits,
        }) => {
            let currency = entity_field(currency_field);
            properties.push(format!(
                "semantic: {{ kind: \"money\", currencyField: {:?}, fractionDigits: {fraction_digits} }}",
                currency.rust_name,
            ));
        }
        Some(FieldSemanticIr::File) => {
            properties.push("semantic: { kind: \"file\" }".to_owned());
        }
        Some(FieldSemanticIr::Files) => {
            properties.push("semantic: { kind: \"files\" }".to_owned());
        }
        None => {}
    }
    if let Some(access) = &field.read_access {
        properties.push(format!(
            "readAccess: {}",
            serde_json::to_string(access).expect("access IR is serializable")
        ));
    }
    if let Some(access) = &field.write_access {
        properties.push(format!(
            "writeAccess: {}",
            serde_json::to_string(access).expect("access IR is serializable")
        ));
    }
    format!("{{ {} }}", properties.join(", "))
}

fn field_kind(field_type: &FieldTypeIr) -> &'static str {
    match field_type {
        FieldTypeIr::Uuid => "uuid",
        FieldTypeIr::String => "string",
        FieldTypeIr::Text => "text",
        FieldTypeIr::Integer => "integer",
        FieldTypeIr::Bigint => "bigint",
        FieldTypeIr::Decimal => "decimal",
        FieldTypeIr::Boolean => "boolean",
        FieldTypeIr::Date => "date",
        FieldTypeIr::Datetime => "datetime",
        FieldTypeIr::Json => "json",
        FieldTypeIr::Enum { .. } => "enum",
        FieldTypeIr::Relation { .. } => "relation",
    }
}

fn humanize(value: &str) -> String {
    let value = value.strip_suffix("_id").unwrap_or(value);
    let mut words = value.split('_');
    words.next().map_or_else(String::new, |first| {
        let mut characters = first.chars();
        let first = characters
            .next()
            .map_or_else(String::new, |character| character.to_uppercase().collect());
        let mut output = format!("{first}{}", characters.collect::<String>());
        for word in words {
            let _ = write!(output, " {word}");
        }
        output
    })
}

fn indent(value: &str, spaces: usize) -> String {
    let prefix = " ".repeat(spaces);
    value
        .lines()
        .map(|line| format!("{prefix}{line}"))
        .collect::<Vec<_>>()
        .join("\n")
}
