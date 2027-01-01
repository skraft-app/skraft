#!/usr/bin/env bash
# Prints the raw material of a CHANGELOG.md entry: what main received between two refs, one
# block per merged branch with the subjects of its commits, then the commits made on main
# directly. A draft to write the user-facing entry from, not the entry itself:
#
#   scripts/changelog.sh [<from> [<to>]]
#   scripts/changelog.sh --uncredited [<from> [<to>]]
#
#   from   the previous release (default: the latest v* tag reachable from <to>, else the
#          whole history)
#   to     the release being written (default: HEAD)
#
# Branches are grouped by their prefix, a hint for the entry's sections: feature/ (Added or
# Changed), fix/ (Fixed), others. A commit's full message: git show -s <sha>.
#
# It ends with the people to credit (CONTRIBUTING.md promises it): who opened the issues the
# commits quote (#84), the maintainers' own aside, asked of GitHub with `gh`. --uncredited prints only
# those whose issue the newest entry of CHANGELOG.md does not quote, and fails if there are any.
set -euo pipefail
cd "$(dirname "$0")/.."

case "${1:-}" in -h | --help) sed -n '2,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'; exit 0 ;; esac

uncredited=false
if [ "${1:-}" = --uncredited ]; then uncredited=true; shift; fi

to="${2:-HEAD}"
if [ -n "${1:-}" ]; then
  from="$1"
else
  from="$(git describe --tags --abbrev=0 --match 'v*' "$to" 2>/dev/null || true)"
fi
range="${from:+$from..}$to"

# The issues the commits quote, opened by someone else than a maintainer (.github/CODEOWNERS) or a
# bot: "#84 login: title". A member of the organization who reports is credited too. A number
# GitHub does not know here is another repository's (SolidCore's); any other failure stops all.
reported() {
  local n out maintainers
  maintainers="$(grep -v '^#' .github/CODEOWNERS | grep -oE '@[A-Za-z0-9-]+' | sort -u)"
  for n in $(git log --format='%B' "$range" | grep -oE '(^|[^[:alnum:]/&])#[0-9]+' | grep -oE '[0-9]+' | sort -nu); do
    if out="$(gh api "repos/skraft-app/skraft/issues/$n" --jq 'select(.pull_request == null and .user.type != "Bot")
        | "#\(.number) \(.user.login): \(.title)"' 2>&1)"; then
      [ -z "$out" ] || grep -qxF "@$(sed -E 's/^#[0-9]+ ([^:]+):.*/\1/' <<<"$out")" <<<"$maintainers" || echo "$out"
    elif ! grep -qE 'HTTP (404|410)' <<<"$out"; then
      echo "issue #$n not read: $out" >&2
      return 1
    fi
  done
}
people="$(reported)"

if $uncredited; then
  entry="$(awk '/^## \[/ { n++ } n == 1' CHANGELOG.md)"
  missing="$(while read -r issue rest; do
    [ -z "$issue" ] || grep -qE "$issue([^0-9]|\$)" <<<"$entry" || echo "$issue $rest"
  done <<<"$people")"
  [ -n "$missing" ] || { echo "everyone is credited"; exit 0; }
  echo "$missing"
  exit 1
fi

echo "# Changes ${from:-from the start} → $to"

# First-parent history of main: merges are the branches, the rest was committed on main.
merges="$(git log --first-parent --merges --reverse --format='%H' "$range")"
direct="$(git log --first-parent --no-merges --reverse --format='%h %as %s' "$range")"

for group in feature fix other; do
  printed=false
  for merge in $merges; do
    subject="$(git log -1 --format='%s' "$merge")"
    branch="$(sed -n "s/^Merge branch '\([^']*\)'.*/\1/p" <<<"$subject")"
    branch="${branch:-$subject}"
    case "$branch" in
      feature/*) kind=feature ;;
      fix/*) kind=fix ;;
      *) kind=other ;;
    esac
    [ "$kind" = "$group" ] || continue
    if ! $printed; then
      case "$group" in
        feature) echo; echo "## Feature branches (Added / Changed)" ;;
        fix) echo; echo "## Fix branches (Fixed)" ;;
        other) echo; echo "## Other branches" ;;
      esac
      printed=true
    fi
    echo
    echo "### $branch ($(git log -1 --format='%h %as' "$merge"))"
    git log --reverse --no-merges --format='- %h %s' "$merge^1..$merge^2"
  done
done

if [ -n "$direct" ]; then
  echo
  echo "## Commits on main"
  echo
  sed 's/^/- /' <<<"$direct"
fi

if [ -n "$people" ]; then
  echo
  echo "## People to credit (who opened the issues quoted)"
  echo
  sed 's/^/- /' <<<"$people"
fi
