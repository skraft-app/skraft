#!/usr/bin/env bash
# Prints the `--config` value that keeps the paths of the machine that compiles out of the
# binaries a release ships (docs/io/autosave.md#the-crashs-report): a panic's place says
# `cargo/registry/src/…/egui-0.33.0/src/ui.rs`, not `/Users/runner/.cargo/registry/…`, in the
# report a user posts. For the CI's release builds (desktop and web):
#
#   cargo build --release --config "$(scripts/remap-paths.sh)"
#
# Not for builds on a developer's machine: flags of their own make another build of everything.
# The flags join the target's own (`.cargo/config.toml`'s for wasm) as a `cfg(all())` table.
set -euo pipefail
cd "$(dirname "$0")/.."

# A path as rustc sees it: Windows' (`C:\…`) under Git Bash.
native() {
  if command -v cygpath > /dev/null; then cygpath -w "$1"; else printf '%s' "$1"; fi
}

cargo_home="$(native "${CARGO_HOME:-$HOME/.cargo}")"
rustup_home="$(native "${RUSTUP_HOME:-$HOME/.rustup}")"
workspace="$(native "$PWD")"
# TOML literal strings: a Windows path's backslashes as they are.
printf "target.'cfg(all())'.rustflags = ['--remap-path-prefix=%s=cargo', '--remap-path-prefix=%s=rustup', '--remap-path-prefix=%s=.']\n" \
  "$cargo_home" "$rustup_home" "$workspace"
