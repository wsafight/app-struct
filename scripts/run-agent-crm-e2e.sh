#!/usr/bin/env bash
set -euo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/m6-e2e-common.sh"
m6_init crm 33417 55417 project false
stage=setup
report() {
  jq -cn --arg stage "$stage" --arg status "$1" --arg expected "$2" --arg actual "$3" \
    '{stage:$stage,status:$status,expected:$expected,actual:$actual,rerun:"bash scripts/run-agent-crm-e2e.sh"}'
}
m6_cleanup_extra() {
  if [[ -n "${web_pid:-}" ]]; then m6_stop_process "$web_pid" INT "-$web_pid" || true; fi
  if [[ -f "$temporary_root/db/postmaster.pid" ]]; then
    pg_ctl -D "$temporary_root/db" -m immediate stop >/dev/null
  fi
  if [[ "$stage" != complete ]]; then report failed "all assertions" "${BASH_LINENO[1]}"; fi
}

unset DATABASE_URL APPSTRUCT_E2E_DATABASE_URL ESCALATION_WEBHOOK_SECRET ESCALATION_WEBHOOK_URL
cp -R "$workspace/starters/b2b-crm-ticketing" "$project"
node - "$project/spec/support.yaml" <<'JS'
const fs = require('node:fs');
const path = process.argv[2];
const source = fs.readFileSync(path, 'utf8');
fs.writeFileSync(path, source.replace('table: tickets', 'table: tickets\n    revision_column: row_version')
  .replace('delete: { role: admin }', 'delete: { deny: true }'));
JS
cd "$workspace"
m6_build_cli >&2
cli="$workspace/target/debug/appstruct"
"$cli" --project "$project" check --deny-warnings >&2
"$cli" --project "$project" generate >&2
report passed "valid spec" "compiled"
stage=migration
password="$(openssl rand -hex 24)"
port="$(node -e 'const srv=require("net").createServer().listen(0,"127.0.0.1",()=>{console.log(srv.address().port);srv.close()})')"
initdb -D "$temporary_root/db" --no-locale -E UTF8 -U postgres -A scram-sha-256 --pwfile=<(printf '%s\n' "$password") >/dev/null
pg_ctl -D "$temporary_root/db" -l "$temporary_root/database.log" -o "-c listen_addresses=127.0.0.1 -c unix_socket_directories='' -p $port" start >/dev/null
APPSTRUCT_E2E_DATABASE_URL="postgresql://postgres:$password@127.0.0.1:$port/postgres"
export DATABASE_URL="$APPSTRUCT_E2E_DATABASE_URL"
if "$cli" --project "$project" db check-writes --entity Ticket >"$temporary_root/preflight.json"; then exit 1; fi
jq -e '.blockers | length > 0' "$temporary_root/preflight.json" >/dev/null
"$cli" --project "$project" migrate dev --accept >/dev/null
"$cli" --project "$project" migrate apply >/dev/null
"$cli" --project "$project" db check-writes --entity Ticket | jq -e '.blockers == [] and .revision_column == "row_version" and .operations == ["create","update"] and .migration_authorized == false' >/dev/null
report passed "isolated database" "migration applied"
stage=api
cargo build --quiet --manifest-path "$project/generated/server/Cargo.toml" --target-dir "$m6_backend_target"
api="http://127.0.0.1:$api_port"
set -m
APPSTRUCT_BIND="127.0.0.1:$api_port" APPSTRUCT_ALLOWED_ORIGIN="http://127.0.0.1:$web_port" \
  "$m6_backend_target/debug/appstruct-generated-server" >"$log" 2>&1 &
dev_pid=$!
set +m
m6_wait_for_url "$api/health/ready" "$dev_pid" "$log" 30
jar="$temporary_root/actor.cookies"
out="$temporary_root/response.json"
actor="$(m6_register "$jar" agent@example.test "$out" correct-horse-battery support_agent)"
m6_create_org "$jar" Alpha "$out"
alpha="$(jq -er .id "$out")"
m6_create_org "$jar" Beta "$out"
beta="$(jq -er .id "$out")"
csrf="$(m6_csrf_token "$jar")"
send() {
  local status="$1" tenant="$2" path="$3" body="$4" revision="${5:-1}" method="${6:-POST}"
  m6_assert_status "$status" "$jar" "$tenant" "$method" "$path" "$out" -H 'Content-Type: application/json' \
    -H "X-CSRF-Token: $csrf" -H "If-Match: \"rev-$revision\"" -d "$body"
  report passed "$method $path $status" "$status"
}
send 201 "$alpha" /api/accounts/ '{"name":"North"}'
account="$(jq -er .id "$out")"
send 201 "$alpha" /api/tickets/ "{\"account_id\":\"$account\",\"subject\":\"Test request\"}"
ticket="$(jq -er .id "$out")"
resource="/api/tickets/$ticket"
send 403 "$alpha" "$resource" '{}' 1 DELETE
close="$resource/_transitions/close"
send 409 "$alpha" "$close" '{"reason":"wrong state"}'
send 200 "$alpha" "$resource/_transitions/resolve" '{}'
send 404 "$beta" "$close" '{"reason":"wrong tenant"}' 2
send 412 "$alpha" "$close" '{"reason":"stale"}'
send 422 "$alpha" "$close" '{}' 2
send 422 "$alpha" "$close" '{"reason":"   "}' 2
send 422 "$alpha" "$resource" '{"close_reason":"bypass"}' 2 PATCH
sql() { psql "$DATABASE_URL" -XqAt -v ON_ERROR_STOP=1 -c "$1"; }
sql "UPDATE _appstruct_auth_accounts SET roles='[\"member\"]' WHERE user_id='$actor'"
send 403 "$alpha" "$close" '{"reason":"not allowed"}' 2
m6_assert_status 200 "$jar" "$alpha" GET "$resource/_transitions" "$out"
jq -e 'all(.allowed_transitions[]; .name != "close")' "$out" >/dev/null
sql "UPDATE _appstruct_auth_accounts SET roles='[\"support_agent\"]' WHERE user_id='$actor'"
m6_assert_status 200 "$jar" "$alpha" GET "$resource" "$out"
jq -e '.revision == 2 and .status == "resolved" and .close_reason == null' "$out" >/dev/null
send 200 "$alpha" "$close" '{"reason":"confirmed"}' 2
jq -e '.revision == 3 and .status == "closed" and .close_reason == "confirmed"' "$out" >/dev/null
stage=count
m6_assert_status 200 "$jar" "$alpha" GET "/api/tickets/?fields=id&page_size=1&filter%5Baccount_id%5D=$account" "$out"
jq -e --arg ticket "$ticket" '.meta.total == 1 and .data == [{id:$ticket}]' "$out" >/dev/null
m6_assert_status 200 "$jar" "$alpha" GET '/api/tickets/?page=1&page_size=1' "$out"
jq -e '.meta.total == 1 and (.data|length) == 1' "$out" >/dev/null
m6_assert_status 200 "$jar" "$beta" GET '/api/tickets/' "$out"
jq -e '.meta.total == 0 and (.data|length) == 0' "$out" >/dev/null
report passed "Alpha=1 Beta=0" "Alpha=1 Beta=0"
stage=rls
sql 'CREATE ROLE observer; GRANT SELECT ON tickets TO observer;'
for tenant in "$alpha" "$beta"; do
  expected=0
  if [[ "$tenant" == "$alpha" ]]; then expected=1; fi
  actual="$(sql "SET ROLE observer; SET app.current_tenant_id='$tenant'; SELECT count(*) FROM tickets")"
  [[ "$actual" == "$expected" ]]
  report passed "$expected" "$actual"
done
stage=reverse
for name in Three One Split; do
  send 201 "$alpha" /api/accounts/ "{\"name\":\"$name\"}"
  customer="$(jq -er .id "$out")"
  count=1
  if [[ "$name" == Three ]]; then count=3; fi
  sql "INSERT INTO tickets (id,tenant_id,account_id,subject,status,created_at)
    SELECT gen_random_uuid(),'$alpha','$customer','sample','open',now() - CASE WHEN '$name'='Split' THEN interval '8 days' ELSE interval '1 hour' END FROM generate_series(1,$count)"
done
sql "INSERT INTO tickets (id,tenant_id,account_id,subject,status) VALUES (gen_random_uuid(),'$alpha','$customer','other','closed')"
related='filter%5Brelated.Ticket.account_id'
for mode in exists none; do
  m6_assert_status 200 "$jar" "$alpha" GET "/api/accounts/?$related%5D=$mode&$related.status%5D=open&$related.created_at%5D=last_168h" "$out"
  expected='["One","Three"]'
  if [[ "$mode" == none ]]; then expected='["North","Split"]'; fi
  jq -e --argjson expected "$expected" '.meta.total == 2 and ([.data[].name] | sort) == $expected' "$out" >/dev/null
  if [[ "$mode" == exists ]]; then
    for name in Three One; do
      customer="$(jq -er --arg name "$name" '.data[] | select(.name==$name).id' "$out")"
      count=1
      if [[ "$name" == Three ]]; then count=3; fi
      m6_assert_status 200 "$jar" "$alpha" GET "/api/tickets/?filter%5Baccount_id%5D=$customer&filter%5Bstatus%5D=open&filter%5Bcreated_at%5D=last_168h" "$out.children"
      jq -e --argjson count "$count" '.meta.total == $count' "$out.children" >/dev/null
    done
  fi
done
report passed 'same child in 168h' 'Three and One only'
stage=approval
send 201 "$alpha" /api/tickets/ "{\"account_id\":\"$customer\",\"subject\":\"Approval\"}"
approval_id="$(jq -er .id "$out")"
approval="/api/tickets/$approval_id/_transitions"
send 200 "$alpha" "$approval/request_escalation" '{"reason":"Requires review"}'
send 403 "$alpha" "$approval/approve_escalation" '{}' 2
sql "UPDATE _appstruct_auth_accounts SET roles='[\"support_manager\"]' WHERE user_id='$actor'"
sql 'ALTER TABLE escalations ADD CONSTRAINT force_failure CHECK (false)'
send 500 "$alpha" "$approval/approve_escalation" '{}' 2
[[ "$(sql "SELECT status FROM tickets WHERE id='$approval_id'")" == awaiting_approval ]]
sql 'ALTER TABLE escalations DROP CONSTRAINT force_failure'
sql "ALTER TABLE _appstruct_product_notifications ADD CONSTRAINT pause_delivery CHECK (event_key NOT LIKE 'approval:%')"
send 200 "$alpha" "$approval/approve_escalation" '{}' 2
send 412 "$alpha" "$approval/approve_escalation" '{}' 2
[[ "$(sql "SELECT count(*) FROM escalations WHERE ticket_id='$approval_id' AND approved_by='$actor' AND delivery='queued'")" == 1 ]]
for attempt in {1..40}; do
  if [[ "$(sql "SELECT count(*) FROM _appstruct_jobs WHERE kind='support.notify_approval' AND last_error IS NOT NULL")" == 1 ]]; then break; fi
  sleep 0.25
done
sql 'ALTER TABLE _appstruct_product_notifications DROP CONSTRAINT pause_delivery'
for attempt in {1..80}; do
  if [[ "$(sql "SELECT count(*) FROM escalations WHERE ticket_id='$approval_id' AND delivery='delivered'")" == 1 ]]; then break; fi
  sleep 0.25
done
[[ "$(sql "SELECT count(*) FROM _appstruct_jobs WHERE kind='support.notify_approval' AND attempts>=2 AND status='succeeded'")" == 1 ]]
[[ "$(sql "SELECT count(*) FROM _appstruct_product_notifications WHERE event_key='approval:$alpha:$approval_id' AND user_id='$actor'")" == 1 ]]
sql "UPDATE _appstruct_auth_accounts SET roles='[\"support_agent\"]' WHERE user_id='$actor'"
report passed 'rollback, one escalation, one delivery' 'notification retried separately'
stage=bulk
sql "INSERT INTO tickets (id,tenant_id,account_id,subject,status)
  SELECT gen_random_uuid(),'$alpha','$customer','Batch ' || position,'open' FROM generate_series(1,63) AS position"
send 200 "$alpha" '/api/tickets/_targets?q=Batch' '{"operation":"update","patch":{"priority":"high"}}'
jq -e '.matched == 63 and (.versions|length) == 63' "$out" >/dev/null
stale="$(jq -r '.versions|keys|first' "$out")"
body="$(jq -c '{ids:(.versions|keys),expected_revisions:.versions,patch:{priority:"high"}}' "$out")"
sql "UPDATE tickets SET row_version=row_version+1 WHERE id='$stale';
  INSERT INTO tickets (id,tenant_id,account_id,subject,status) VALUES (gen_random_uuid(),'$alpha','$customer','Batch late','open')"
batch="$(sql 'SELECT gen_random_uuid()')"
for attempt in 1 2; do
  m6_assert_status 200 "$jar" "$alpha" PATCH /api/tickets/_bulk "$out" -H 'Content-Type: application/json' -H "X-CSRF-Token: $csrf" -H "Idempotency-Key: $batch" -d "$body"
  jq -e --arg stale "$stale" '(.succeeded|length)==62 and (.failed|length)==1 and .failed[0].id==$stale' "$out" >/dev/null
done
[[ "$(sql "SELECT count(*) FROM tickets WHERE subject LIKE 'Batch%' AND priority='normal'")" == 2 ]]
m6_assert_status 200 "$jar" "$alpha" GET /api/_tasks "$out"
jq -e --arg batch "$batch" '.meta.total==1 and .data[0].batch_id==$batch and .data[0].succeeded==62' "$out" >/dev/null
m6_assert_status 200 "$jar" "$beta" GET /api/_tasks "$out"
jq -e '.meta.total==0' "$out" >/dev/null
report passed '63 frozen' '62 updated, stale and late untouched, replay deduplicated'
stage=dashboard
sql "INSERT INTO tickets (id,tenant_id,account_id,subject,status,priority)
  SELECT gen_random_uuid(),'$alpha','$customer','Urgent ' || position,'open','urgent' FROM generate_series(1,7) AS position"
filters='filter%5Bstatus%5D=open&filter%5Bpriority%5D=urgent'
for expected in 7 6; do
  m6_assert_status 200 "$jar" "$alpha" GET "/api/tickets/_aggregate?metrics=count&$filters" "$out"
  jq -e --argjson expected "$expected" '.data[0].count == $expected' "$out" >/dev/null
  m6_assert_status 200 "$jar" "$alpha" GET "/api/tickets/?$filters" "$out"
  jq -e --argjson expected "$expected" '.meta.total == $expected and (.data|length) == $expected' "$out" >/dev/null
  if [[ "$expected" == 7 ]]; then
    send 200 "$alpha" "/api/tickets/$(jq -er '.data[0].id' "$out")/_transitions/start_work" '{}'
  fi
done
report passed 'urgent open KPI matches list' '7 before, 6 after start_work'
urgent_ticket="$(jq -er '.data[0].id' "$out")"
stage=browser
if [[ "${APPSTRUCT_SKIP_BROWSER:-0}" == 1 ]]; then
  report not_run 'browser' 'API suite only'
else
  send 201 "$alpha" /api/tickets/ "{\"account_id\":\"$account\",\"subject\":\"Browser request\",\"assignee_id\":\"$actor\"}"
  browser_ticket="$(jq -er .id "$out")"
  send 200 "$alpha" "/api/tickets/$browser_ticket/_transitions/resolve" '{}'
  pnpm --dir "$project/generated/web" install --frozen-lockfile >&2
  pnpm --dir "$project/generated/web" run typecheck >&2
  set -m
  PUBLIC_API_URL="$api" pnpm --dir "$project/generated/web" run dev --host 127.0.0.1 --port "$web_port" --strict-port >"$temporary_root/web.log" 2>&1 &
  web_pid=$!
  set +m
  m6_wait_for_url "http://127.0.0.1:$web_port" "$web_pid" "$temporary_root/web.log" 120
  m6_run_playwright crm "CRM_TEST_TICKET=$browser_ticket" "CRM_URGENT_TICKET=$urgent_ticket" >&2
  report passed 'browser' 'confirmed reason on ticket'
fi
stage=complete
