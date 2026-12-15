#!/usr/bin/env bash
set -euo pipefail

workspace="$(cd "$(dirname "$0")/.." && pwd)"
temporary_root="$(mktemp -d "${TMPDIR:-/tmp}/appstruct-template-build.XXXXXX")"

cleanup() {
  case "$temporary_root" in
    "${TMPDIR:-/tmp}"/appstruct-template-build.*) rm -r "$temporary_root" ;;
    *) echo "refusing to remove unexpected path: $temporary_root" >&2 ;;
  esac
}
trap cleanup EXIT

if [[ -n "${APPSTRUCT_TEMPLATE_CLI:-}" ]]; then
  cli="$APPSTRUCT_TEMPLATE_CLI"
  if [[ ! -x "$cli" ]]; then
    echo "APPSTRUCT_TEMPLATE_CLI must name an executable CLI" >&2
    exit 2
  fi
else
  cargo build --locked --manifest-path "$workspace/Cargo.toml" -p appstruct-cli
  cli="$workspace/target/debug/appstruct"
fi
template="${APPSTRUCT_TEMPLATE:-saas}"
project="$temporary_root/ci-check"
case "$template" in
  ai-workbench|b2b-crm-ticketing)
    mkdir -p "$project"
    git -C "$workspace" archive "HEAD:starters/$template" | tar -x -C "$project"
    ;;
  *) "$cli" --project "$temporary_root" new ci-check --template "$template" ;;
esac
unset DATABASE_URL
if [[ "$template" == minimal ]]; then
  "$cli" --project "$project" check --format json | tee "$temporary_root/check.json"
  jq -e '.valid and (.diagnostics | length == 1) and
    (.diagnostics[0] | .severity == "warning" and .code == "AS3070" and
      (.message | startswith("entity `Note` allows anonymous ")))' "$temporary_root/check.json" >/dev/null
else
  "$cli" --project "$project" check --deny-warnings
fi
"$cli" --project "$project" migrate dev --accept
"$cli" --project "$project" build
"$cli" --project "$project" deploy verify
cd "$project/generated/web"
pnpm audit --prod --audit-level high
pnpm run lint
pnpm run typecheck
pnpm run test
