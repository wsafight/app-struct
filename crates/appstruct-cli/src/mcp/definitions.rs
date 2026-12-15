use serde_json::{Value, json};

pub(super) fn tool_definitions() -> Value {
    json!([
        {
            "name":"appstruct_plan",
            "description":"Preview changes between baseline and candidate project directories. Pass the previous plan_id as expect to detect stale plans.",
            "inputSchema":{"type":"object","required":["baseline"],"properties":{"project":{"type":"string"},"baseline":{"type":"string"},"expect":{"type":"string"}}}
        },
        {
            "name": "appstruct_context",
            "description":"Find an entity, field, workflow transition, page, query or command and its editable source.",
            "inputSchema":{"type":"object","required":["object"],"properties":{"project":{"type":"string"},"object":{"type":"string","examples":["Ticket.close","Ticket.subject","commands.EscalateTicket"]}}}
        },
        {
            "name": "appstruct_schema",
            "description": "Return the Draft 2020-12 JSON Schema for AppStruct YAML specs. Pass an optional `section` (a top-level property or $defs key) to retrieve a focused slice.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "section": {
                        "type": "string",
                        "description": "Optional top-level property or $defs entry name to extract instead of the full schema."
                    }
                }
            }
        },
        {
            "name": "appstruct_check",
            "description": "Validate appstruct.yaml and spec/*.yaml, build normalized IR in memory, and verify custom web symbol references. Returns structured diagnostics.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": {
                        "type": "string",
                        "description": "Project directory or path inside an AppStruct project. Defaults to server --project or current working directory."
                    },
                    "deny_warnings": {
                        "type": "boolean",
                        "description": "Treat non-fatal warnings as validation failures."
                    }
                }
            }
        },
        {
            "name": "appstruct_access_preview",
            "description": "Evaluate declared CRUD and field-level access rules for a sample actor without running the server or database.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "entity": {
                        "type": "string",
                        "description": "Optional entity name or full IR ID (e.g. 'Task' or 'Work::Task')."
                    },
                    "authenticated": { "type": "boolean" },
                    "roles": {
                        "type": "array",
                        "items": { "type": "string" }
                    },
                    "actor_id": { "type": "string" },
                    "tenant_id": { "type": "string" }
                }
            }
        },
        {
            "name": "appstruct_access_matrix",
            "description": "Compute the full declared CRUD and field-level access permission matrix across anonymous, authenticated, and every configured role.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "entity": {
                        "type": "string",
                        "description": "Optional entity name or full IR ID (e.g. 'Task' or 'Work::Task')."
                    }
                }
            }
        },
        {
            "name": "appstruct_migrate_plan",
            "description": "Compute the forward-only PostgreSQL migration diff, SQL preview, and migration lint warnings against .appstruct/schema.snapshot.json without writing files or connecting to a database.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "deny_warnings": { "type": "boolean" }
                }
            }
        },
        {
            "name": "appstruct_migrate_lint",
            "description": "Run forward-only PostgreSQL migration safety lint checks against .appstruct/schema.snapshot.json without writing files or connecting to a database.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "deny_warnings": { "type": "boolean" }
                }
            }
        },
        {
            "name": "appstruct_impact",
            "description": "Compute the deterministic change-impact and blast-radius index (relations, aggregates, workflows, dashboards, extensions, reports) from the compiled IR.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" }
                }
            }
        },
        {
            "name": "appstruct_db_pull",
            "description": "Inspect a live PostgreSQL schema via DATABASE_URL and generate or diff an AppStruct YAML domain draft.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "schema": {
                        "type": "string",
                        "description": "PostgreSQL schema to inspect (default: 'public')."
                    },
                    "tables": {"type":"array", "minItems":1, "items":{"type":"string", "minLength":1}},
                    "output": {
                        "type": "string",
                        "description": "Project-relative output path (default: 'spec/imported.yaml')."
                    },
                    "mode": {
                        "type": "string",
                        "enum": ["create", "check", "diff"],
                        "description": "Whether to write the draft ('create'), check drift ('check'), or return a unified diff ('diff'). Defaults to 'diff'."
                    },
                    "access": {
                        "type": "string",
                        "enum": ["none", "public", "authenticated", "role", "owner"],
                        "description": "Optional access policy preset for imported entities."
                    },
                    "role": { "type": "string" },
                    "owner": { "type": "string" }
                }
            }
        },
        {
            "name": "appstruct_generate",
            "description": "Run deterministic code generation (Rust backend, React web app, OpenAPI, IR) or check whether generated files are up to date.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "project": { "type": "string" },
                    "check": {
                        "type": "boolean",
                        "description": "Verify generated files are current without writing them."
                    }
                }
            }
        }
    ])
}
