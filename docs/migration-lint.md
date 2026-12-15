# Migration Lint

Run this read-only check before accepting or applying a migration. It never writes migrations,
snapshots, or database state.

```bash
appstruct migrate lint
appstruct migrate lint --deny-warnings --format json
```

The command compiles the current App Spec, compares it with `.appstruct/schema.snapshot.json`, and
reports stable issue codes:

| Code | Meaning |
| --- | --- |
| `AS4201` | Destructive schema or data change |
| `AS4202` | Existing-table operation may lock rows |
| `AS4203` | Operation needs manual SQL review |
| `AS4204` | Non-null column added without a default or backfill |

It exits non-zero for errors. Warnings become errors when `--deny-warnings` is supplied.

## Tenant policies and older snapshots

New tables receive tenant policies in the same migration. Enabling RLS on existing tables requires lock review. Removing a policy is destructive and is never automatic.

Older projects may list `rls_tables` in `.appstruct/schema.snapshot.json` without the corresponding SQL. Run `appstruct migrate status` against the deployed database; an empty `migrate plan` only compares snapshots. For missing policies on an otherwise current schema, run `appstruct generate` and review the relevant RLS statements in `generated/database/0001_initial.sql`. Put only the missing statements in a new numbered migration, retaining the current snapshot checksum directive from the latest migration. Do not replay the initial schema or modify applied files. Review any changed policies separately. Test on a staging copy, then run `appstruct migrate apply` and `appstruct migrate status`.

## See also

- [Upgrading](upgrading.md) when an update plan is destructive
- [Deployment](deployment.md) for production `migrate status` / `migrate apply`
- [Schema indexes](schema-indexes.md) — adding an index can be a locking warning
