#!/usr/bin/env bash
# Makes the user guide's images (docs/guide.md#images): launches the app built here on
# preferences of its own (the language asked, light theme, nothing reopened, no update check:
# the user's preferences and window untouched), as a user sees it (SKRAFT_GUIDE_SHOTS: no build
# badge, no control mark, no toasts), plays the guide's scenarios against it and
# writes each shot to guide/images/<language>/<shot>.png, then quits it.
#
#   scripts/guide-shots.sh [--language <language>] [scenario…]
#                       all the scenarios, or the ones named; French by default
#
#   SKRAFT_GUIDE_PORT   the control channel's port for this launch (default 7871)
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
port="${SKRAFT_GUIDE_PORT:-7871}"
language="fr"
scenarios=()
while [ $# -gt 0 ]; do
  case "$1" in
    --language) language="${2:?--language needs a language}"; shift 2 ;;
    *) scenarios+=("$1"); shift ;;
  esac
done

cargo build --workspace --quiet

work="$(mktemp -d)"
app_pid=""
cleanup() {
  # This launch's app only, by its pid.
  if [ -n "$app_pid" ] && kill -0 "$app_pid" 2>/dev/null; then kill "$app_pid"; fi
  rm -rf "$work"
}
trap cleanup EXIT

cat > "$work/preferences.json" <<JSON
{ "locale": "$language", "theme": "Light", "reopen_documents": false, "updates": { "check": false } }
JSON
token="guide-$(od -An -N8 -tx1 /dev/urandom | tr -d ' \n')"

# The community's news and tiers: fixed data of the guide's, never the day's (docs/ui/community.md).
SKRAFT_PREFERENCES="$work/preferences.json" SKRAFT_GUIDE_SHOTS=1 SKRAFT_CONTROL=1 SKRAFT_CONTROL_PORT="$port" \
  SKRAFT_CONTROL_TOKEN="$token" SKRAFT_LAUNCHER="guide-shots.sh" \
  SKRAFT_COMMUNITY_URL="file://$root/apps/guide/community/community.json" \
  target/debug/skraft > "$work/app.log" 2>&1 &
app_pid=$!

# Its channel up: at most 30 s.
for _ in $(seq 1 60); do
  if SKRAFT_CONTROL_TOKEN="$token" target/debug/skraft-guide ping --port "$port" > /dev/null 2>&1; then break; fi
  if ! kill -0 "$app_pid" 2>/dev/null; then
    echo "the app quit at launch:" >&2
    cat "$work/app.log" >&2
    exit 1
  fi
  sleep 0.5
done

SKRAFT_CONTROL_TOKEN="$token" target/debug/skraft-guide shots --port "$port" --language "$language" ${scenarios[@]+"${scenarios[@]}"}
