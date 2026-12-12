#!/usr/bin/env bash
# Tries a SolidCore revision on the branch that follows upstream, feature/solidcore-next, in
# its worktree ../skraft-solidcore-next (made by scripts/new-worktree.sh when missing), and
# measures it against main (docs/README.md#toolchain-and-dependencies):
#
#   scripts/solidcore-next.sh [<rev>] [--no-tests] [--no-imports] [--runs <n>]
#
#   rev           the upstream commit to try (default: the mirror's HEAD); a short one is
#                 resolved with `gh`
#   --no-tests    the quirk tests only, not the whole suite
#   --no-imports  no timed STEP imports
#   --runs <n>    each import run n times, the fastest kept (default 2; 1 for a quick look)
#
# In order, stopping at the first that fails:
#   1. the revision into the worktree's Cargo.toml (every SolidCore crate) and Cargo.lock;
#   2. `cargo build --workspace`: a break in SolidCore's API prints its errors, to adapt on
#      the branch;
#   3. the quirk tests (crates/kernel/tests/kernel/solidcore_quirks.rs): one that fails is a
#      bug fixed upstream, whose workaround can go;
#   4. the rest of the suite;
#   5. each STEP file of SOLIDCORE_NEXT_STEPS (paths split by ':'; by default
#      ~/Downloads/Cruise_Assembly.step and ~/Downloads/Ender3-V2.step, those that exist)
#      imported by skraft-import, main's then the branch's, twice each (--runs), once no build
#      runs and the load is under half the cores: time, CPU time, file size, bodies left out,
#      and which ones differ.
#      Main's binary comes from the main worktree, built there when it is on main (otherwise
#      the imports are skipped).
#
# Nothing is committed: the new revision stays in the worktree, to adapt and commit when it is
# worth following, or to drop with `git -C ../skraft-solidcore-next checkout -- .`. A worktree
# with changes other than Cargo.toml and Cargo.lock (adaptations under way) is refused.
# The report and the logs: target/solidcore-next/<rev>/ in the worktree.
set -euo pipefail

usage() {
  sed -n '2,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'
  exit "${1:-0}"
}

mirror="https://github.com/tangency-labs/solidcore"
rev="" tests=true imports=true runs=2
while [ $# -gt 0 ]; do
  case "$1" in
    --no-tests) tests=false ;;
    --no-imports) imports=false ;;
    --runs)
      runs="${2:-}"
      [[ "$runs" =~ ^[1-9][0-9]*$ ]] || { echo "--runs needs a count" >&2; usage 2 >&2; }
      shift
      ;;
    -h | --help) usage 0 ;;
    -*) echo "unknown option: $1" >&2; usage 2 >&2 ;;
    *) [ -z "$rev" ] || { echo "too many arguments" >&2; usage 2 >&2; }; rev="$1" ;;
  esac
  shift
done

# The main worktree (the repository's own folder) and the branch's, wherever this is run from.
common="$(cd "$(dirname "$0")" && git rev-parse --path-format=absolute --git-common-dir)"
main="$(dirname "$common")"
dest="$(dirname "$main")/$(basename "$main")-solidcore-next"
if [ ! -d "$dest" ]; then
  "$main/scripts/new-worktree.sh" solidcore-next
fi
cd "$dest"

dirty="$(git status --porcelain | grep -v -E '^[ M]{2} (Cargo\.toml|Cargo\.lock)$' || true)"
if [ -n "$dirty" ]; then
  echo "$dest has changes under way (commit them or drop them first):" >&2
  echo "$dirty" >&2
  exit 1
fi

# 1. The revision.
pinned() { grep -E '^solidcore = ' "$1" | grep -o -E '[0-9a-f]{40}'; }
current="$(pinned Cargo.toml)"
base="$(pinned "$main/Cargo.toml")"
if [ -z "$rev" ]; then
  rev="$(git ls-remote "$mirror" HEAD | cut -f1)"
elif ! [[ "$rev" =~ ^[0-9a-f]{40}$ ]]; then
  rev="$(gh api "repos/tangency-labs/solidcore/commits/$rev" --jq .sha)"
fi
[[ "$rev" =~ ^[0-9a-f]{40}$ ]] || { echo "no such revision: $rev" >&2; exit 1; }
short="${rev:0:9}"
out="$dest/target/solidcore-next/$short"
mkdir -p "$out"
report="$out/report.txt"
: >"$report"
say() { echo "$@" | tee -a "$report"; }
trap 'echo; echo "report: $report"' EXIT

ahead() { gh api "repos/tangency-labs/solidcore/compare/$1...$2" --jq .total_commits 2>/dev/null || echo "?"; }
say "SolidCore $short ($(date '+%Y-%m-%d %H:%M'))"
say "  main at ${base:0:9}: $(ahead "$base" "$rev") commits ahead"
say "  branch at ${current:0:9}: $(ahead "$current" "$rev") commits ahead"
if [ "$current" != "$rev" ]; then
  sed -i.bak "s/$current/$rev/g" Cargo.toml && rm Cargo.toml.bak
fi

# 2. The build.
say ""
if ! cargo build --workspace >"$out/build.log" 2>&1; then
  say "build: FAILED (the API to adapt; $out/build.log)"
  grep -E '^error|^ *--> ' "$out/build.log" | tee -a "$report"
  exit 1
fi
say "build: OK"

# 3, 4. The tests.
failures() { { grep -E '^ +(FAIL|SIGSEGV|SIGABRT|TIMEOUT) ' "$1" || true; } | sed -E 's/^ +[A-Z]+ +\[[^]]*\] +(\([^)]*\) +)?/  /' | sort -u; }
cargo nextest run --workspace --no-fail-fast solidcore_quirks >"$out/quirks.log" 2>&1 || true
fixed="$(failures "$out/quirks.log")"
if [ -n "$fixed" ]; then
  say "quirk tests failing (bugs fixed upstream: drop their workarounds, then the tests):"
  say "$fixed"
else
  say "quirk tests: every bug still there"
fi
if $tests; then
  if cargo nextest run --workspace --no-fail-fast -E 'not test(solidcore_quirks)' >"$out/tests.log" 2>&1; then
    say "tests: $(grep -E '^ +Summary' "$out/tests.log" | sed -E 's/^ +Summary +\[[^]]*\] +//')"
  else
    say "tests: FAILED ($out/tests.log)"
    say "$(failures "$out/tests.log")"
  fi
fi

# 5. The imports.
$imports || exit 0
steps="${SOLIDCORE_NEXT_STEPS:-$HOME/Downloads/Cruise_Assembly.step:$HOME/Downloads/Ender3-V2.step}"
files=()
IFS=: read -r -a listed <<<"$steps"
for f in "${listed[@]}"; do
  [ -f "$f" ] && files+=("$f")
done
say ""
if [ ${#files[@]} -eq 0 ]; then
  say "imports: no STEP file (SOLIDCORE_NEXT_STEPS)"
  exit 0
fi
if [ "$(git -C "$main" branch --show-current)" != "main" ]; then
  say "imports: skipped, the main worktree is not on main"
  exit 0
fi
(cd "$main" && cargo build --workspace --bin skraft-import >"$out/build-main.log" 2>&1) || {
  say "imports: main's skraft-import does not build ($out/build-main.log)"
  exit 1
}
cargo build --workspace --bin skraft-import >>"$out/build.log" 2>&1

# Timed once nothing compiles and the load is under half the cores (30 minutes at most): a
# build skews the times, an open app (SketchUp, a browser) hardly.
cores="$(getconf _NPROCESSORS_ONLN)"
busy() {
  pgrep -x rustc >/dev/null || pgrep -x cargo >/dev/null ||
    [ "$(uptime | sed -E 's/.*load averages?: *([0-9.]+).*/\1/' | cut -d. -f1)" -ge $((cores / 2)) ]
}
waited=0
while busy && [ $waited -lt 1800 ]; do
  [ $waited -eq 0 ] && echo "waiting for the machine to be quiet before timing…"
  sleep 15
  waited=$((waited + 15))
done
busy && say "(timed on a busy machine: compare with care)"

# One import: "<real> <user> <size> <left out>", its log kept.
import() {
  local bin="$1" file="$2" log="$3"
  /usr/bin/time -p "$bin" "$file" "$log.skraft" >"$log" 2>"$log.time" || true
  local real user size left
  real="$(awk '/^real/ {print $2}' "$log.time")"
  user="$(awk '/^user/ {print $2}' "$log.time")"
  size=0
  [ -f "$log.skraft" ] && size="$(wc -c <"$log.skraft" | tr -d ' ')"
  left="$(awk '/^  excluded:/ {print $2}' "$log")"
  echo "$real $user $size ${left:-0}"
}
# The bodies a log leaves out, one per line: "<product> / <body>".
left_out() { awk '/^  excluded:/ {on = 1; next} on && /^    / {sub(/^    /, ""); print substr($0, 1, index($0, ": ") - 1); next} {on = 0}' "$1" | sort; }

for f in "${files[@]}"; do
  name="$(basename "$f" | sed -E 's/\.[^.]+$//')"
  say "$name"
  say "  $(printf '%-6s %8s %8s %10s %9s' '' 'real s' 'CPU s' 'size MB' 'left out')"
  for side in main next; do
    bin="$dest/target/debug/skraft-import"
    [ "$side" = main ] && bin="$main/target/debug/skraft-import"
    best=""
    for run in $(seq "$runs"); do
      r="$(import "$bin" "$f" "$out/$name.$side.$run.log")"
      # The fastest run.
      if [ -z "$best" ] || awk -v a="${r%% *}" -v b="${best%% *}" 'BEGIN {exit !(a < b)}'; then best="$r"; fi
    done
    read -r real user size left <<<"$best"
    say "  $(printf '%-6s %8s %8s %10s %9s' "$side" "$real" "$user" "$(awk -v s="$size" 'BEGIN {printf "%.1f", s / 1e6}')" "$left")"
  done
  left_out "$out/$name.main.1.log" >"$out/$name.main.left"
  left_out "$out/$name.next.1.log" >"$out/$name.next.left"
  comm -23 "$out/$name.main.left" "$out/$name.next.left" | sed 's/^/  + recovered: /' | tee -a "$report"
  comm -13 "$out/$name.main.left" "$out/$name.next.left" | sed 's/^/  - newly lost: /' | tee -a "$report"
done
