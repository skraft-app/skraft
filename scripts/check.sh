#!/usr/bin/env bash
# The checks before a merge (docs/tests.md#running-them), scoped by what the tree changes
# against its base:
#
#   - docs, notes, scripts, CI only (docs/, .claude/, .github/, scripts/, *.md at the root):
#     nothing to run;
#   - the user guide only (guide/): its tests;
#   - anything else: rustfmt, Clippy with its warnings denied, the whole suite.
#
# A tree checked (clean, committed) is noted in the repository's git folder, shared by its
# worktrees, and never checked again at the same scope: the merge --no-ff of a branch checked
# when main had not moved lands that same tree.
#
#   scripts/check.sh [--base <rev>] [--full]
#     --base <rev>   what the tree is compared with: by default, where the branch left main;
#                    on main, origin/main (what is not pushed yet)
#     --full         every check, whatever the diff
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

base=""
want=""
while [ $# -gt 0 ]; do
  case "$1" in
    --base) base="${2:?--base needs a revision}"; shift 2 ;;
    --full) want="full"; shift ;;
    *) echo "usage: scripts/check.sh [--base <rev>] [--full]" >&2; exit 2 ;;
  esac
done

branch="$(git branch --show-current)"
if [ -z "$base" ]; then
  if [ "$branch" = "main" ]; then base="origin/main"; else base="$(git merge-base main HEAD)"; fi
fi

# The scopes, ordered: a tree checked at one is checked at the ones below.
level() { case "$1" in none) echo 0 ;; guide) echo 1 ;; full) echo 2 ;; esac; }

# What the tree changes: committed since the base, staged, edited, untracked.
changed="$( { git diff --name-only "$base"; git ls-files --others --exclude-standard; } | sort -u)"
scope="none"
while IFS= read -r f; do
  [ -z "$f" ] && continue
  case "$f" in
    docs/*|.claude/*|.github/*|scripts/*) ;;
    guide/*) scope="guide" ;;
    */*) scope="full"; break ;;
    *.md) ;;
    *) scope="full"; break ;;
  esac
done <<< "$changed"
if [ -n "$want" ]; then scope="$want"; fi

count="$(printf '%s' "$changed" | grep -c . || true)"
echo "check: $count files changed since $(git rev-parse --short "$base") — scope: $scope"
if [ "$branch" != "main" ] && [ "$(git merge-base main HEAD)" != "$(git rev-parse main)" ]; then
  echo "check: main moved since this branch left it — what lands is the merge's tree: check it after the merge, before pushing"
fi

# The tree checked, when there is one to note: a clean, committed tree.
tree=""
if [ -z "$(git status --porcelain)" ]; then tree="$(git rev-parse 'HEAD^{tree}')"; fi
stamps="$(git rev-parse --git-common-dir)/skraft-checked"
if [ -n "$tree" ] && [ -f "$stamps" ]; then
  done_at="$(awk -v t="$tree" '$1 == t { print $2 }' "$stamps" | tail -1)"
  if [ -n "$done_at" ] && [ "$(level "$done_at")" -ge "$(level "$scope")" ]; then
    echo "check: tree ${tree:0:12} already checked ($done_at): nothing to run"
    exit 0
  fi
fi

step() {
  local name="$1"; shift
  local start=$SECONDS
  echo "check: $name"
  "$@"
  echo "check: $name — $((SECONDS - start)) s"
}

# The guide's tests: its own binary (pages, scenarios played headless, translations) and the
# app's coverage of the guide (apps/skraft/src/guide_coverage.rs).
guide_tests='binary_id(skraft-guide::guide) | (package(skraft) & test(/^guide_coverage::/))'

case "$scope" in
  none)
    echo "check: nothing to run (docs, notes, scripts, CI)" ;;
  guide)
    step "the guide's tests" cargo nextest run --workspace --no-fail-fast -E "$guide_tests" ;;
  full)
    step "rustfmt" cargo fmt --all -- --check
    step "clippy" cargo clippy --workspace --all-targets -- -D warnings
    step "the suite" cargo nextest run --workspace ;;
esac

if [ -n "$tree" ] && [ "$scope" != "none" ]; then
  echo "$tree $scope $(date +%Y-%m-%dT%H:%M:%S)" >> "$stamps"
fi
echo "check: ok"
