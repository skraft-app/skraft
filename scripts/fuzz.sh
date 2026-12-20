#!/usr/bin/env bash
# Fuzzes the reading of a `.skraft` file (docs/tests.md#fuzzing): what the app does with a file
# that came from anyone, fed inputs libFuzzer mutates for as long as asked.
#
#   scripts/fuzz.sh <target> [seconds] [-- <libFuzzer option>…]
#
#   skraft_zip       the file's bytes as they are: the ZIP layer first
#   skraft_entries   its entries, put into a ZIP as they come: their JSON mutated
#   seconds          how long it runs (default 300; 0: until stopped)
#
# The seeds are the guide's scenarios' models (`skraft-guide save`), made once into fuzz/seeds/
# (delete the folder to make them again), with a dictionary of the keys they use. What the
# fuzzer finds worth keeping grows fuzz/corpus/<target>/, kept between runs; an input that
# fails goes to fuzz/artifacts/<target>/, then becomes a test of its own in the crate it fails.
# `SKRAFT_FUZZ_REPORT=1 fuzz/target/<host>/release/<target> -runs=0 fuzz/corpus/<target>` says
# how far each input of the corpus goes (skraft_fuzz::open).
#
# cargo-fuzz (`cargo install cargo-fuzz`) builds the target with the coverage instrumentation
# in fuzz/target/, apart from the main build: its first build compiles everything again.
# Without a sanitizer (`-s none`), on the stable toolchain of the repository.
set -euo pipefail
cd "$(dirname "$0")/.."

target=${1:-}
case "$target" in
  skraft_zip | skraft_entries) shift ;;
  *) echo "usage: scripts/fuzz.sh skraft_zip|skraft_entries [seconds] [-- <libFuzzer option>…]" >&2; exit 2 ;;
esac
seconds=300
if [[ $# -gt 0 && $1 != "--" ]]; then seconds=$1; shift; fi
[[ ${1:-} == "--" ]] && shift

command -v cargo-fuzz >/dev/null || { echo "cargo-fuzz missing: cargo install cargo-fuzz" >&2; exit 1; }

# The seeds: the scenarios' models, their entries in skraft_entries's form (`\0@@ <name>\n`,
# skraft_fuzz::MARK), the keys of their JSON as a dictionary.
if [[ ! -d fuzz/seeds/skraft_zip ]]; then
  rm -rf fuzz/seeds
  cargo run -q --bin skraft-guide -- save fuzz/seeds/skraft_zip >/dev/null
  mkdir -p fuzz/seeds/skraft_entries
  for file in fuzz/seeds/skraft_zip/*.skraft; do
    out=fuzz/seeds/skraft_entries/$(basename "$file" .skraft)
    : >"$out"
    while IFS= read -r name; do
      printf '\0@@ %s\n' "$name" >>"$out"
      unzip -p "$file" "$name" >>"$out"
    done < <(unzip -Z1 "$file")
  done
  for file in fuzz/seeds/skraft_zip/*.skraft; do unzip -p "$file" '*.json'; done |
    grep -oE '"[A-Za-z_][A-Za-z0-9_]*":' | sort -u | sed 's/"/\\"/g; s/.*/"&"/' >fuzz/skraft.dict
fi

mkdir -p "fuzz/corpus/$target"
cargo fuzz run --fuzz-dir fuzz -s none "$target" "fuzz/corpus/$target" "fuzz/seeds/$target" -- \
  -dict=fuzz/skraft.dict -max_total_time="$seconds" -timeout=20 -rss_limit_mb=4096 \
  -print_final_stats=1 "$@"
