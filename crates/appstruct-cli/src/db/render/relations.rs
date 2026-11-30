use super::helpers::yaml_string;
use super::types::spec_type;
use appstruct_migrate::{
    IntrospectedColumn, IntrospectedForeignKey, IntrospectedSchema, IntrospectedTable,
    IntrospectedView,
};
use std::collections::BTreeMap;
use std::fmt::Write;

pub(super) fn render_access_rule(output: &mut String, kind: &str, value: &str) {
    output.push_str("    access:\n");
    for operation in ["list", "read", "create", "update", "delete"] {
        let _ = writeln!(
            output,
            "      {operation}: {{ {kind}: {} }}",
            yaml_string(value)
        );
    }
}

pub(super) fn usable_relations<'schema>(
    schema: &'schema IntrospectedSchema,
    entities: &BTreeMap<&'schema str, String>,
    warnings: &mut Vec<String>,
) -> BTreeMap<(&'schema str, &'schema str), &'schema IntrospectedForeignKey> {
    let tables = schema
        .tables
        .iter()
        .map(|table| (table.name.as_str(), table))
        .collect::<BTreeMap<_, _>>();
    let mut relations = BTreeMap::new();
    for key in &schema.foreign_keys {
        let valid = key.source_columns.len() == 1
            && key.target_columns.len() == 1
            && key.target_schema == schema.name
            && entities.contains_key(key.source_table.as_str())
            && entities.contains_key(key.target_table.as_str())
            && tables.get(key.target_table.as_str()).is_some_and(|table| {
                table.primary_key == key.target_columns && key.on_delete != "set_default"
            });
        if valid {
            let relation_key = (key.source_table.as_str(), key.source_columns[0].as_str());
            if relations.insert(relation_key, key).is_some() {
                warnings.push(format!(
                    "column `{}.{}` has multiple foreign keys and needs review",
                    key.source_table, key.source_columns[0]
                ));
            }
        } else {
            warnings.push(format!(
                "foreign key `{}` was kept as scalar field(s), not a relation: {}",
                key.name,
                unusable_relation_reason(schema, entities, &tables, key)
            ));
        }
    }
    relations
}

fn unusable_relation_reason(
    schema: &IntrospectedSchema,
    entities: &BTreeMap<&str, String>,
    tables: &BTreeMap<&str, &IntrospectedTable>,
    key: &IntrospectedForeignKey,
) -> String {
    if key.source_columns.len() != 1 || key.target_columns.len() != 1 {
        return format!(
            "composite mapping [{}] -> [{}] is not supported; keep the imported scalar fields and model the association in application code",
            key.source_columns.join(", "),
            key.target_columns.join(", ")
        );
    }
    if key.target_schema != schema.name {
        return format!(
            "target `{}.{}` is outside imported schema `{}`; import that schema separately and model the association in application code",
            key.target_schema, key.target_table, schema.name
        );
    }
    if !entities.contains_key(key.source_table.as_str()) {
        return format!("source table `{}` was omitted", key.source_table);
    }
    if !entities.contains_key(key.target_table.as_str()) {
        return format!("target table `{}` was omitted", key.target_table);
    }
    if key.on_delete == "set_default" {
        return "ON DELETE SET DEFAULT is not supported".to_owned();
    }
    if tables
        .get(key.target_table.as_str())
        .is_some_and(|table| table.primary_key != key.target_columns)
    {
        return format!(
            "target column `{}` is not the target entity primary key",
            key.target_columns[0]
        );
    }
    "the database relation does not match the generated entity contract".to_owned()
}

pub(super) fn select_surrogate_unique_key(
    table: &IntrospectedTable,
) -> Option<&IntrospectedColumn> {
    table
        .unique_constraints
        .iter()
        .filter(|columns| columns.len() == 1)
        .find_map(|columns| {
            let name = &columns[0];
            table.columns.iter().find(|column| {
                &column.name == name
                    && !column.nullable
                    && column.name != "revision"
                    && spec_type(column).supports_primary_key()
            })
        })
}

pub(super) fn select_view_key(view: &IntrospectedView) -> Option<&IntrospectedColumn> {
    view.columns
        .iter()
        .find(|column| column.name == "id" && spec_type(column).supports_primary_key())
        .or_else(|| {
            view.columns.iter().find(|column| {
                column.name != "revision" && spec_type(column).supports_primary_key()
            })
        })
}
