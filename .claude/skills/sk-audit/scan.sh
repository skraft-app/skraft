#!/usr/bin/env bash
# The mechanical pass of /sk-audit: facts to start the review from, never a verdict. Each
# section prints candidates; the skill reads the code behind them before reporting any.
#
#   .claude/skills/sk-audit/scan.sh [all | <rev> | <path>...]
#     (none)   the Rust files changed since the latest v* tag
#     all      every Rust file of the workspace
#     <rev>    the Rust files changed since that revision
#     <path>   the Rust files under these paths (a crate, a folder, a file)
#
# What the tests and scripts/check.sh already hold (rustfmt, Clippy's default lints, the kit's
# raw buttons in kit/guard.rs, the catalogs' keys and ellipses in crates/i18n) is not scanned.
set -euo pipefail
root="$(git rev-parse --show-toplevel)"
cd "$root"
out="target/sk-audit"
mkdir -p "$out"

# The scope: the Rust files to audit, one per line, in $out/scope.txt.
if [ $# -eq 0 ]; then
  tag="$(git describe --tags --abbrev=0 --match 'v*' 2>/dev/null || true)"
  if [ -z "$tag" ]; then echo "scan: no v* tag, give a scope (all, <rev> or <path>)" >&2; exit 2; fi
  label="changed since $tag"
  git diff --name-only --diff-filter=AMR "$tag" -- '*.rs' >"$out/scope.txt"
elif [ "$1" = "all" ]; then
  label="the whole workspace"
  git ls-files -- '*.rs' >"$out/scope.txt"
elif [ $# -eq 1 ] && git rev-parse --verify --quiet "$1^{commit}" >/dev/null && [ ! -e "$1" ]; then
  label="changed since $1"
  git diff --name-only --diff-filter=AMR "$1" -- '*.rs' >"$out/scope.txt"
else
  label="under $*"
  git ls-files -- "$@" | grep '\.rs$' >"$out/scope.txt" || true
fi
n="$(grep -c . "$out/scope.txt" || true)"
echo "## Scope: $label — $n Rust files ($out/scope.txt)"
[ "$n" -gt 0 ] || exit 0
in_scope() { grep -F -f "$out/scope.txt" || true; }

# Clippy, past its default lints: long or tangled functions, clones and copies that cost.
echo
echo "## Clippy, extra lints (in scope)"
cargo clippy --workspace --all-targets --message-format short -- \
  -W clippy::too_many_lines -W clippy::cognitive_complexity -W clippy::redundant_clone \
  -W clippy::needless_pass_by_value -W clippy::large_types_passed_by_value \
  -W clippy::large_futures -W clippy::implicit_clone -W clippy::inefficient_to_string \
  -W clippy::needless_collect -W clippy::match_same_arms -W clippy::similar_names \
  2>&1 | grep -E '^[^ ]+\.rs:[0-9]+:[0-9]+: (warning|error)' | in_scope | sort -u >"$out/clippy.txt" || true
cut -d' ' -f3- "$out/clippy.txt" | sed -E 's/: .*//' | sort | uniq -c | sort -rn | head -20 || true
echo "($(grep -c . "$out/clippy.txt" || true) warnings: $out/clippy.txt)"

# Design pages cited by the code, or listed in a page's `code:`, that are not there.
echo
echo "## Dead links between code and docs"
{
  while IFS= read -r f; do
    { grep -noE 'docs/[A-Za-z0-9_./-]+\.md' "$f" 2>/dev/null || true; } | while IFS=: read -r line path; do
      [ -e "$path" ] || echo "$f:$line cites $path, gone"
    done
  done <"$out/scope.txt"
  for page in $(git ls-files 'docs/*.md'); do
    sed -n '/^code: \[/{s/^code: \[//;s/\]$//;p;q;}' "$page" | tr ',' '\n' | sed 's/^ *//' |
      while IFS= read -r path; do
        [ -z "$path" ] || [ -e "$path" ] || echo "$page lists $path in its code:, gone"
      done
  done
} | tee "$out/dead-links.txt"
[ -s "$out/dead-links.txt" ] || echo "(none)"

# Functions of the same name in several files, one of them in scope: duplicate candidates.
# Trait methods and tests are left out (fns.awk), and names any type may hold (new, from…).
echo
echo "## Same function name in several files (in scope)"
git ls-files -- '*.rs' | grep -vE '(^|/)tests?(\.rs$|/)|(^|/)benches/' |
  xargs awk -f "$(dirname "$0")/fns.awk" |
  grep -vE '^(new|default|show|ui|draw|paint|build|run|main|apply|name|kind|label|parse|update|reset|clear|with_[a-z0-9_]*|to_[a-z0-9_]*|as_[a-z0-9_]*|from_[a-z0-9_]*|is_[a-z0-9_]*) ' |
  sort >"$out/fns.txt"
awk '{ split($2, a, ":"); files[$1] = files[$1] " " a[1]; sites[$1] = sites[$1] " " $2 }
     END { for (f in files) { n = split(files[f], l, " "); delete u; c = 0;
             for (i = 1; i <= n; i++) if (!(l[i] in u)) { u[l[i]] = 1; c++ }
             if (c > 1) print c, f, sites[f] } }' "$out/fns.txt" |
  sort -rn >"$out/same-names-all.txt"
in_scope <"$out/same-names-all.txt" >"$out/same-names.txt"
# Compound names first, the longest first: `side_points` twice says more than `start` ten times.
awk '$2 ~ /_/ { print length($2), $0 }' "$out/same-names.txt" | sort -rn | cut -d' ' -f2- |
  head -40 | cut -c1-200
echo "($(grep -c . "$out/same-names.txt" || true) names: $out/same-names.txt)"

# Copied blocks, when jscpd is installed (npm i -g jscpd).
echo
echo "## Copied blocks"
if command -v jscpd >/dev/null; then
  jscpd --silent --reporters json --output "$out/jscpd" --min-lines 12 --format rust \
    --ignore '**/target/**' crates apps >/dev/null 2>&1 || true
  if [ -f "$out/jscpd/jscpd-report.json" ]; then
    python3 - "$out/jscpd/jscpd-report.json" "$out/scope.txt" <<'PY' | tee "$out/copies.txt"
import json, os, sys
scope = set(open(sys.argv[2]).read().split())
dups = json.load(open(sys.argv[1])).get("duplicates", [])
# jscpd names a file from below the roots it was given (`tools/src/…`): back to the
# repository's path.
def path(name):
    return next((f"{root}/{name}" for root in ("crates", "apps") if os.path.exists(f"{root}/{name}")), name)
rows = []
for d in dups:
    a, b = d["firstFile"], d["secondFile"]
    pa, pb = path(a["name"]), path(b["name"])
    if pa in scope or pb in scope:
        rows.append((d["lines"], f'{pa}:{a["start"]}-{a["end"]} = {pb}:{b["start"]}-{b["end"]}'))
for lines, row in sorted(rows, reverse=True)[:40]:
    print(f"{lines:4} lines  {row}")
print(f"({len(rows)} copies touching the scope)")
PY
  fi
else
  echo "(jscpd not installed: npm i -g jscpd; the review looks for copies by reading)"
fi

# Dependencies declared and not used, when cargo-machete is installed.
echo
echo "## Unused dependencies"
if command -v cargo-machete >/dev/null; then
  cargo machete 2>&1 | grep -vE '^(Analyzing|Done|$)' || echo "(none)"
else
  echo "(cargo-machete not installed: cargo install cargo-machete)"
fi

# The largest files in scope: where splitting may help.
echo
echo "## Largest files in scope"
xargs wc -l <"$out/scope.txt" | grep -v ' total$' | sort -rn | head -10
