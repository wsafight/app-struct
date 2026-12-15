#!/usr/bin/env bash
set -euo pipefail
umask 077
if [[ $# -lt 2 || ! -f "$1/appstruct.yaml" ]]; then
  printf 'usage: bash scripts/agent-workspace.sh PROJECT COMMAND [ARG...]\n' >&2
  exit 2
fi
cd "$1"
shift
root=$(mktemp -d "${TMPDIR:-/tmp}/appstruct-agent.XXXXXXXX")
cleanup() {
  if [[ -e "$root/db/postmaster.pid" ]]; then
    pg_ctl -D "$root/db" -m fast stop >/dev/null || return 1
  fi
  rm -r -- "$root"
}
trap cleanup EXIT
trap 'exit 130' INT TERM HUP
password=$(openssl rand -hex 24)
initdb -D "$root/db" --no-locale -E UTF8 -U postgres -A scram-sha-256 --pwfile=<(printf '%s\n' "$password") >/dev/null
read -r db_port api_port web_port < <(node <<'JS'
const net = require('node:net');
const reserve = () => new Promise(resolve => {
  const server = net.createServer().listen(0, '127.0.0.1', () => resolve(server));
});
Promise.all([reserve(),reserve(),reserve()]).then(servers => {
  console.log(servers.map(server => server.address().port).join(' '));
  servers.forEach(server => server.close());
});
JS
)
pg_ctl -D "$root/db" -l "$root/postgres.log" -o "-c listen_addresses=127.0.0.1 -c unix_socket_directories='' -p $db_port" start >/dev/null
PGPASSWORD="$password" createdb -h 127.0.0.1 -p "$db_port" -U postgres appstruct_test
export DATABASE_URL="postgresql://postgres:$password@127.0.0.1:$db_port/appstruct_test"
export APPSTRUCT_ISOLATED_DATABASE_URL="$DATABASE_URL" APPSTRUCT_E2E_DATABASE_URL="$DATABASE_URL"
export APPSTRUCT_API_PORT="$api_port" APPSTRUCT_WEB_PORT="$web_port"
export APPSTRUCT_E2E_API_PORT="$api_port" APPSTRUCT_E2E_WEB_PORT="$web_port"
export APPSTRUCT_ALLOWED_ORIGIN="http://127.0.0.1:$web_port"
unset APPSTRUCT_PREVIEW_URL ESCALATION_WEBHOOK_SECRET ESCALATION_WEBHOOK_URL
printf 'Isolated workspace: %s (API %s, web %s, PostgreSQL %s)\n' "$PWD" "$api_port" "$web_port" "$db_port" >&2
"$@"
