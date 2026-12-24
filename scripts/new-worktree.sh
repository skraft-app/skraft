#!/usr/bin/env bash
# Creates a worktree beside the repository, ../skraft-<name>, on a new branch from main,
# with main's build cache cloned so its first build compiles what differs from main's last
# build only:
#
#   scripts/new-worktree.sh <name> [branch] [--build]
#
#   name      the worktree's suffix (letters, digits, -): ../skraft-<name>
#   branch    the branch to make from main (default: feature/<name>); an existing one is
#             checked out as it is
#   --build   then `cargo build --workspace` in it, so it is ready
#
# The cache is cloned (copy-on-write on APFS: instant, no space until files differ), not
# shared: each worktree builds on its own, in parallel with the others. Three traps:
#   - main's target/ is cloned only while nothing compiles there (else the cache is half
#     written): the script waits for that build to end.
#   - Cargo judges freshness by modification times: a checkout's are all new, and every crate
#     of ours would be compiled again. Files and folders the same as main's take main's times
#     (scripts/same-times.py); those that differ stay new. The sources naming their own folder
#     (CARGO_MANIFEST_DIR) are touched: built in main, they would read main's files.
#   - The cache is as fresh as main's last build: Cargo.lock or Cargo.toml changed since (a
#     branch updating the dependencies merged without building main), the dependencies are
#     compiled again, SolidCore included. The script warns; build main first to avoid it.
#   - The cache must be `cargo build --workspace`'s: Cargo unifies a dependency's features
#     among the packages it builds only, so `cargo run --bin skraft` alone (after a
#     `cargo clean`) compiles other variants of the deep ones (once_cell, under egui and wgpu)
#     and the worktree compiles most dependencies again (not SolidCore). The script warns too.
# Then build and test with `--workspace`: `-p <crate>` unifies the dependencies' features
# differently, and they (SolidCore included) are compiled again from scratch.
set -euo pipefail

usage() {
  sed -n '2,/^set -euo/p' "$0" | sed '$d' | sed 's/^# \{0,1\}//'
  exit "${1:-0}"
}

name="" branch="" build=false
for arg in "$@"; do
  case "$arg" in
    --build) build=true ;;
    -h | --help) usage 0 ;;
    -*) echo "unknown option: $arg" >&2; usage 2 >&2 ;;
    *)
      if [ -z "$name" ]; then name="$arg"
      elif [ -z "$branch" ]; then branch="$arg"
      else echo "too many arguments" >&2; usage 2 >&2
      fi
      ;;
  esac
done
[ -n "$name" ] || usage 2 >&2
[[ "$name" =~ ^[A-Za-z0-9][A-Za-z0-9-]*$ ]] || { echo "bad name: $name (letters, digits, -)" >&2; exit 2; }
branch="${branch:-feature/$name}"

# The main worktree (the repository's own folder), wherever this is run from.
common="$(cd "$(dirname "$0")" && git rev-parse --path-format=absolute --git-common-dir)"
main="$(dirname "$common")"
dest="$(dirname "$main")/$(basename "$main")-$name"
[ ! -e "$dest" ] || { echo "$dest exists already" >&2; exit 1; }

# 1. Nothing compiling in main: rustc writing into its target/, or a build script of it (not
#    the app or the MCP server running from target/debug).
compiling() {
  # scripts/warm-main.sh at work, between two compilations too.
  { [ -f "$main/target/warm-main.pid" ] && kill -0 "$(cat "$main/target/warm-main.pid")" 2>/dev/null; } ||
  pgrep -f "rustc .*$main/target/" >/dev/null || pgrep -f "$main/target/[^ ]*/build/[^ ]*/build-script-build" >/dev/null
}
waited=false
while compiling; do
  $waited || echo "main is compiling: waiting for it to end before cloning its cache (Ctrl-C to give up)…"
  waited=true
  sleep 5
done

# 1b. Main's cache not a `cargo build --workspace` one, or built before its dependencies last
#     changed: no help for them. The guide's program dates that build: `cargo run --bin skraft`
#     does not make it, and its features (imagequant's) are the ones an app-only build lacks.
if [ -d "$main/target" ]; then
  built="$main/target/debug/skraft-guide"
  why=""
  if [ ! -e "$built" ]; then
    why="was not made by \`cargo build --workspace\` (no target/debug/skraft-guide): the dependencies'
  features differ from a workspace build's, and most of them (egui, wgpu…)"
  elif [ "$main/Cargo.lock" -nt "$built" ] || [ "$main/Cargo.toml" -nt "$built" ]; then
    why="predates its Cargo.lock / Cargo.toml: the dependencies, SolidCore included,"
  fi
  if [ -n "$why" ]; then
    echo "warning: main's build cache $why will be compiled again in the new worktree." >&2
    echo "  To avoid it, give up (Ctrl-C) and run \`cargo build --workspace\` in $main first." >&2
    echo "  Going on in 10 s…" >&2
    sleep 10
  fi
fi

# 2. The worktree, on its branch.
if git -C "$main" show-ref --verify --quiet "refs/heads/$branch"; then
  git -C "$main" worktree add "$dest" "$branch"
else
  git -C "$main" worktree add -b "$branch" "$dest" main
fi

# 3. Main's cache cloned (but its scratch folder), copy-on-write where the file system can.
if [ -d "$main/target" ]; then
  mkdir "$dest/target"
  for entry in "$main/target"/* "$main/target"/.[!.]*; do
    [ -e "$entry" ] || continue
    [ "$(basename "$entry")" = "tmp" ] && continue
    case "$(uname -s)" in
      Darwin) cp -cRp "$entry" "$dest/target/" ;;
      *) cp -a --reflink=auto "$entry" "$dest/target/" ;;
    esac
  done
  python3 "$(dirname "$0")/same-times.py" "$main" "$dest"
  echo "main's build cache cloned into $dest/target"
else
  echo "main has no target/ yet: nothing to clone, the first build compiles everything"
fi

# 4. The private working notes (ignored by git): one live file, main's, shared by every worktree.
if [ -e "$main/docs/REVIEW.md" ]; then
  ln -s "$main/docs/REVIEW.md" "$dest/docs/REVIEW.md"
fi

# 5. Ready to build?
if $build; then
  (cd "$dest" && cargo build --workspace)
fi

echo
echo "Worktree $dest on $branch. Build and test there with --workspace (not -p <crate>)."
