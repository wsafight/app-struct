use super::*;

#[test]
fn renders_deterministic_entities_relations_and_review_warnings() {
    let schema = fixture();
    let first = render(&schema);
    let second = render(&schema);

    assert_eq!(first.source, second.source);
    assert_eq!(first.warnings, second.warnings);
    assert_eq!(first.entity_count, 2);
    let preview = crate::db::preview::build(&first);
    assert!(
        preview
            .entities
            .iter()
            .any(|entity| entity.entity == "Project"
                && entity.page == "/projects"
                && entity.api == "/api/projects/")
    );
    assert!(first.source.contains("  Project:\n"));
    assert!(first.source.contains("    table: \"projects\"\n"));
    assert!(first.source.contains("        type: enum\n"));
    assert!(
        first
            .source
            .contains("        values: [\"planned\", \"active\"]\n")
    );
    assert!(first.source.contains("        default: \"planned\"\n"));
    assert!(first.source.contains("  Task:\n"));
    assert!(first.source.contains(
        "      project:\n        type: relation\n        target: Project\n        column: \"project_id\"\n        on_delete: cascade\n"
    ));
    assert!(first.source.contains("        generated: auto_increment\n"));
    assert!(!first.source.contains("      payload:\n"));
    assert!(first.warnings.iter().any(|warning| {
        warning.contains("tasks.payload")
            && warning.contains("bytea")
            && warning.contains("omitted")
    }));
    assert!(!first.source.contains("    access:\n"));
    assert!(
        first
            .warnings
            .iter()
            .any(|warning| warning.contains("native PostgreSQL enum"))
    );
    assert!(first.source.contains("    indexes:\n"));
    assert!(first.source.contains("unique: true"));
    assert!(
        first
            .warnings
            .iter()
            .any(|warning| warning.contains("audit_entries") && warning.contains("omitted"))
    );
}

#[test]
fn renders_role_and_owner_access_policies() {
    let schema = fixture();
    let role = render_with_access(&schema, &AccessMode::Role("admin".to_owned()));
    assert!(role.source.contains("      list: { role: \"admin\" }\n"));
    for operation in ["create", "update", "delete"] {
        assert!(
            role.source
                .contains(&format!("      {operation}: {{ deny: true }}\n"))
        );
    }
    assert!(
        role.source
            .contains("Access rules were selected during import")
    );

    let owner = render_with_access(&schema, &AccessMode::Owner("owner".to_owned()));
    assert!(owner.source.contains("      list: { owner: \"owner\" }\n"));
    assert!(owner.source.contains("      delete: { deny: true }\n"));
}

#[test]
fn normalizes_quoted_identifiers_but_preserves_database_names() {
    let schema = IntrospectedSchema {
        name: "public".to_owned(),
        tables: vec![IntrospectedTable {
            name: "CRM Contacts".to_owned(),
            columns: vec![
                column("Contact ID", "uuid", false),
                column("Display Name", "character varying", false),
            ],
            primary_key: vec!["Contact ID".to_owned()],
            unique_constraints: Vec::new(),
            indexes: Vec::new(),
        }],
        views: Vec::new(),
        foreign_keys: Vec::new(),
    };

    let draft = render(&schema);
    assert!(draft.source.contains("  CrmContact:\n"));
    assert!(draft.source.contains("    table: \"CRM Contacts\"\n"));
    assert!(draft.source.contains("      contact_id:\n"));
    assert!(draft.source.contains("        column: \"Contact ID\"\n"));
    assert!(draft.source.contains("      display_name:\n"));
    assert!(draft.source.contains("        column: \"Display Name\"\n"));
}

#[test]
fn imports_domain_base_types_and_omits_incompatible_columns() {
    let mut code = column("code", "character varying", false);
    code.domain_schema = Some("public".to_owned());
    code.domain_name = Some("short_code".to_owned());
    code.max_length = Some(12);
    let mut generated = column("search_name", "text", true);
    generated.generated = true;
    let schema = IntrospectedSchema {
        name: "public".to_owned(),
        tables: vec![IntrospectedTable {
            name: "projects".to_owned(),
            columns: vec![
                column("id", "uuid", false),
                code,
                generated,
                column("tags", "ARRAY", true),
            ],
            primary_key: vec!["id".to_owned()],
            unique_constraints: Vec::new(),
            indexes: vec![IntrospectedIndex {
                name: "idx_projects_tags".to_owned(),
                columns: vec!["tags".to_owned()],
                unique: false,
                method: "btree".to_owned(),
                operator_class: None,
                predicate: None,
            }],
        }],
        views: Vec::new(),
        foreign_keys: Vec::new(),
    };

    let draft = render(&schema);
    assert!(draft.source.contains(
        "      code:\n        type: string\n        required: true\n        max_length: 12\n"
    ));
    assert!(!draft.source.contains("      search_name:\n"));
    assert!(!draft.source.contains("      tags:\n"));
    assert!(!draft.source.contains("    indexes:\n"));
    assert!(
        draft
            .warnings
            .iter()
            .any(|warning| warning.contains("public.short_code"))
    );
    assert!(draft.warnings.iter().any(|warning| {
        warning.contains("projects.search_name") && warning.contains("omitted")
    }));
    assert!(
        draft
            .warnings
            .iter()
            .any(|warning| { warning.contains("projects.tags") && warning.contains("ARRAY") })
    );
}

#[test]
fn explains_composite_keys_and_cross_schema_relations() {
    let schema = IntrospectedSchema {
        name: "public".to_owned(),
        tables: vec![
            IntrospectedTable {
                name: "memberships".to_owned(),
                columns: vec![
                    column("organization_id", "uuid", false),
                    column("user_id", "uuid", false),
                ],
                primary_key: vec!["organization_id".to_owned(), "user_id".to_owned()],
                unique_constraints: Vec::new(),
                indexes: Vec::new(),
            },
            IntrospectedTable {
                name: "projects".to_owned(),
                columns: vec![
                    column("id", "uuid", false),
                    column("account_id", "uuid", false),
                ],
                primary_key: vec!["id".to_owned()],
                unique_constraints: Vec::new(),
                indexes: Vec::new(),
            },
        ],
        views: Vec::new(),
        foreign_keys: vec![IntrospectedForeignKey {
            name: "projects_account_fkey".to_owned(),
            source_table: "projects".to_owned(),
            source_columns: vec!["account_id".to_owned()],
            target_schema: "identity".to_owned(),
            target_table: "accounts".to_owned(),
            target_columns: vec!["id".to_owned()],
            on_delete: "restrict".to_owned(),
        }],
    };

    let draft = render(&schema);
    assert!(draft.warnings.iter().any(|warning| {
        warning.contains("primary key [organization_id, user_id]")
            && warning.contains("surrogate key")
    }));
    assert!(draft.warnings.iter().any(|warning| {
        warning.contains("projects_account_fkey")
            && warning.contains("identity.accounts")
            && warning.contains("kept as scalar")
    }));
}

fn fixture() -> IntrospectedSchema {
    let mut state = column("state", "USER-DEFINED", false);
    state.udt_schema = "public".to_owned();
    state.udt_name = "project_state".to_owned();
    state.enum_values = vec!["planned".to_owned(), "active".to_owned()];
    state.default = Some("'planned'::project_state".to_owned());
    let mut created = column("created_at", "timestamp with time zone", false);
    created.default = Some("CURRENT_TIMESTAMP".to_owned());
    let mut task_id = column("id", "bigint", false);
    task_id.identity = true;
    IntrospectedSchema {
        name: "public".to_owned(),
        tables: vec![
            IntrospectedTable {
                name: "audit_entries".to_owned(),
                columns: vec![column("message", "text", false)],
                primary_key: Vec::new(),
                unique_constraints: Vec::new(),
                indexes: Vec::new(),
            },
            IntrospectedTable {
                name: "projects".to_owned(),
                columns: vec![
                    column("id", "uuid", false),
                    column("name", "character varying", false),
                    state,
                    created,
                ],
                primary_key: vec!["id".to_owned()],
                unique_constraints: vec![vec!["name".to_owned()]],
                indexes: Vec::new(),
            },
            IntrospectedTable {
                name: "tasks".to_owned(),
                columns: vec![
                    task_id,
                    column("project_id", "uuid", false),
                    column("title", "text", false),
                    column("payload", "bytea", true),
                ],
                primary_key: vec!["id".to_owned()],
                unique_constraints: vec![vec!["project_id".to_owned(), "title".to_owned()]],
                indexes: Vec::new(),
            },
        ],
        views: Vec::new(),
        foreign_keys: vec![IntrospectedForeignKey {
            name: "tasks_project_id_fkey".to_owned(),
            source_table: "tasks".to_owned(),
            source_columns: vec!["project_id".to_owned()],
            target_schema: "public".to_owned(),
            target_table: "projects".to_owned(),
            target_columns: vec!["id".to_owned()],
            on_delete: "cascade".to_owned(),
        }],
    }
}

#[test]
fn imports_views_and_materialized_views_as_readonly_resources() {
    let schema = IntrospectedSchema {
        name: "public".to_owned(),
        tables: Vec::new(),
        views: vec![
            IntrospectedView {
                name: "active_accounts".to_owned(),
                materialized: false,
                columns: vec![column("id", "uuid", false), column("email", "text", false)],
            },
            IntrospectedView {
                name: "daily_revenue_summary".to_owned(),
                materialized: true,
                columns: vec![
                    column("summary_id", "bigint", false),
                    column("total_cents", "bigint", false),
                ],
            },
            IntrospectedView {
                name: "nameless_metrics".to_owned(),
                materialized: false,
                columns: vec![column("label", "text", false)],
            },
        ],
        foreign_keys: Vec::new(),
    };

    let draft = render_with_access(&schema, &AccessMode::Authenticated);
    assert_eq!(draft.entity_count, 2);
    assert!(draft.source.contains("Read-only PostgreSQL view"));
    assert!(
        draft
            .source
            .contains("Read-only PostgreSQL materialized view")
    );
    assert!(draft.source.contains("  ActiveAccount:\n"));
    assert!(draft.source.contains("  DailyRevenueSummary:\n"));
    assert!(
        draft
            .source
            .contains("      list: { authenticated: true }\n")
    );
    assert!(
        draft
            .source
            .contains("      read: { authenticated: true }\n")
    );
    assert!(!draft.source.contains("create:"));
    assert!(!draft.source.contains("update:"));
    assert!(!draft.source.contains("delete:"));
    assert!(
        draft
            .warnings
            .iter()
            .any(|w| w.contains("nameless_metrics") && w.contains("omitted"))
    );
}

#[test]
fn bridges_composite_pk_via_unique_surrogate_key_and_guides_existing_user_table() {
    let schema = IntrospectedSchema {
        name: "public".to_owned(),
        tables: vec![
            IntrospectedTable {
                name: "tenant_memberships".to_owned(),
                columns: vec![
                    column("tenant_id", "uuid", false),
                    column("user_id", "uuid", false),
                    column("surrogate_id", "uuid", false),
                ],
                primary_key: vec!["tenant_id".to_owned(), "user_id".to_owned()],
                unique_constraints: vec![vec!["surrogate_id".to_owned()]],
                indexes: Vec::new(),
            },
            IntrospectedTable {
                name: "users".to_owned(),
                columns: vec![
                    column("id", "uuid", false),
                    column("email", "character varying", false),
                ],
                primary_key: vec!["id".to_owned()],
                unique_constraints: vec![vec!["email".to_owned()]],
                indexes: Vec::new(),
            },
        ],
        views: Vec::new(),
        foreign_keys: Vec::new(),
    };

    let draft = render(&schema);
    assert_eq!(draft.entity_count, 2);
    assert!(draft.source.contains("  TenantMembership:\n"));
    assert!(
        draft
            .source
            .contains("      surrogate_id:\n        type: uuid\n        primary_key: true\n")
    );
    assert!(
        draft
            .warnings
            .iter()
            .any(|w| w.contains("tenant_memberships") && w.contains("surrogate_id"))
    );
    assert!(
        draft
            .warnings
            .iter()
            .any(|w| w.contains("existing user table") && w.contains("modules.auth"))
    );
}

fn column(name: &str, data_type: &str, nullable: bool) -> IntrospectedColumn {
    IntrospectedColumn {
        name: name.to_owned(),
        data_type: data_type.to_owned(),
        udt_schema: "pg_catalog".to_owned(),
        udt_name: data_type.to_owned(),
        domain_schema: None,
        domain_name: None,
        nullable,
        default: None,
        identity: false,
        generated: false,
        max_length: None,
        enum_values: Vec::new(),
    }
}
