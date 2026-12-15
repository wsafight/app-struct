# Preview PostgreSQL read-only

## Select visible columns

Outside an application project, set `APPSTRUCT_PREVIEW_URL` to a dedicated read-only account's connection URL. This example assumes `public.tickets` has a readable primary key `id` and a `subject` column:

```bash
appstruct preview --table tickets --column id --column subject --save tickets.json
```

This checks permissions and structure without reading business rows. The file stores only the schema, table and ordered column names. Ordinary and partitioned tables with readable primary keys are supported.

## Confirm before reading rows

```bash
appstruct preview --open tickets.json --show-rows --page 1 --page-size 25
```

The terminal requires `yes` before reading rows. Database grants and PostgreSQL RLS apply, but application policies do not run. Inspect resources that depend on application authorization inside the application. Keep real rows out of agent prompts.

## Import a schema draft

[Create a project and configure `DATABASE_URL`](existing-database.md). In the project directory, select the tables to import:

```bash
appstruct --format json db pull --table accounts --table tickets
```

The command writes `spec/imported.yaml` locally, without changing the source database. An inaccessible requested table stops the pull. `review.facts` describes catalog structure, `requires_confirmation` flags relationship meaning, tenancy and permissions, and `unknown` lists unmodeled details.

Keep the trailing `# appstruct.catalog:` metadata. Repeat the same selection with `--diff` or `--check` to compare structure without overwriting the draft or comparing handwritten labels and policies. The summary excludes rows and default expressions and cannot replace migration preflight.
