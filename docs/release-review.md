# Release review and approval

## Collect build evidence

After building, run `appstruct plan --baseline ../previous` and `appstruct --format json deploy verify`.
Collect `source_id`, `plan_id`, `build_id` and a `checks` array in a separate JSON evidence file.
Each check needs `name`, `status` (`passed`), `expected`, `actual` and `rerun` strings. Include every
scenario in the plan's `verify` list, `runtime_policy`, `migration_rehearsal`, `rls` when enabled,
and the names listed in the optional `scenarios/required.json` string array. Record actual results
for this build in trusted CI. Missing, duplicate, failed and skipped checks block approval.

## Approval and recording

```bash
candidate=(--baseline ../previous --environment production --evidence ../evidence.json)
appstruct deploy review "${candidate[@]}"
appstruct deploy approve "${candidate[@]}" --review-id "$REVIEW_ID" --actor "$REVIEWER" --action migration
appstruct deploy record "${candidate[@]}" --approval-id "$APPROVAL_ID" --actor "$OPERATOR" --action migration --outcome "$OUTCOME"
```

Review is read-only. After approval, run the separate migration job and record `succeeded` or
`failed`. Obtain a separate approval for `--action application`. Each approval accepts one result.
Source, plan, target, evidence and artifacts must still match. Fly and Railway no longer apply
migrations during deployment. The CLI never deploys or authenticates reviewers. Restrict approvals
and evidence production in CI and protect the archives in `.appstruct/releases/` against changes.

See [deployment](deployment.md) for the migration and application release jobs.
