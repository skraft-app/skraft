#!/usr/bin/env bash
# Writes the symbols of an executable (macOS, Linux) before it is stripped: a sorted list of
# addresses and mangled names, gzipped, which scripts/symbolicate.sh reads
# (docs/io/autosave.md#the-frames-names). Called by package-macos.sh and package-linux.sh.
#   scripts/save-symbols.sh <executable> <file.symbols.gz>
set -euo pipefail
exe="${1:?usage: save-symbols.sh <executable> <file.symbols.gz>}"
out="${2:?usage: save-symbols.sh <executable> <file.symbols.gz>}"
mkdir -p "$(dirname "$out")"
nm -n "$exe" | awk 'NF == 3 && $2 ~ /^[TtWw]$/ { print $1, $3 }' | gzip -9 > "$out"
# An executable stripped already has next to none: a report could never be read.
count="$(gzip -dc "$out" | wc -l | tr -d ' ')"
[ "$count" -gt 1000 ] || { echo "$exe has only $count symbols: already stripped?" >&2; exit 1; }
