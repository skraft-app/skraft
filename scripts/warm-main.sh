#!/usr/bin/env bash
# Brings main's build cache up to date in the background, after a merge: what the app, the
# tests, Clippy and the web's check build, so that the next worktree (scripts/new-worktree.sh)
# clones a cache already warm. Run by scripts/drop-worktree.sh once a merged branch is dropped.
#
#   scripts/warm-main.sh
#
# It returns at once; what it does goes to main's target/warm-main.log. Nothing is done when the
# main worktree is not on main, or while another run is at it: that one starts again by itself
# when main has moved meanwhile. It checks nothing: a failure is only in its log.
set -euo pipefail

common="$(cd "$(dirname "$0")" && git rev-parse --path-format=absolute --git-common-dir)"
main="$(dirname "$common")"

if [ "${1:-}" != "--run" ]; then
  if [ "$(git -C "$main" branch --show-current)" != "main" ]; then
    echo "the main worktree is not on main: its build cache is left as it is"
    exit 0
  fi
  mkdir -p "$main/target"
  # The script read whole before it runs: the merge just made may have changed it.
  nohup nice -n 10 bash -c "$(cat "$0")" "$main/scripts/warm-main.sh" --run >> "$main/target/warm-main.log" 2>&1 < /dev/null &
  echo "main's build cache is brought up to date in the background ($main/target/warm-main.log)"
  exit 0
fi

# One run at a time, by its pid: a run killed leaves none alive.
lock="$main/target/warm-main.pid"
if [ -f "$lock" ] && kill -0 "$(cat "$lock")" 2>/dev/null; then exit 0; fi
echo $$ > "$lock"
trap 'rm -f "$lock"' EXIT

cd "$main"
built=""
while [ "$(git branch --show-current)" = "main" ] && [ "$(git rev-parse HEAD)" != "$built" ]; do
  built="$(git rev-parse HEAD)"
  start=$SECONDS
  echo "$(date '+%F %T') $(git rev-parse --short HEAD)"
  # The app first: the one waited for.
  cargo build --quiet --workspace || true
  cargo nextest run --cargo-quiet --workspace --no-run || true
  # As scripts/check.sh runs it: Clippy checks everything again under other arguments.
  cargo clippy --quiet --workspace --all-targets -- -D warnings || true
  for web_crate in skraft skraft-kernel-worker skraft-packing-worker; do
    cargo check --quiet --lib --target wasm32-unknown-unknown -p "$web_crate" || true
  done
  echo "$(date '+%F %T') done in $((SECONDS - start)) s"
done
