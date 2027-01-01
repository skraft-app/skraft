#!/usr/bin/env bash
# Prints a crash's report with its frames' names: each `skraft+0x1a2b3c` followed by the function
# there (docs/io/autosave.md#the-frames-names). The symbols are those of the version and the
# platform the report's first line names, downloaded from its release, or the file given.
#   scripts/symbolicate.sh <report.txt> [<file.symbols.gz>]
set -euo pipefail
report="${1:?usage: symbolicate.sh <report.txt> [<file.symbols.gz>]}"
symbols="${2:-}"

if [ -z "$symbols" ]; then
  # « Skraft 0.0.25 (macos-aarch64) — … »
  found="$(sed -nE 's/.*Skraft ([0-9][0-9.]*) \(([a-z]+)-([a-z0-9_]+)\).*/\1 \2 \3/p' "$report" | head -1)"
  [ -n "$found" ] || { echo "no « Skraft <version> (<os>-<arch>) » in $report: give the symbols' file" >&2; exit 1; }
  read -r version os arch <<< "$found"
  if [ "$os" = windows ]; then
    echo "a Windows report: see docs/io/autosave.md#the-frames-names (llvm-symbolizer)" >&2; exit 1
  fi
  if [ "$os-$arch" = macos-aarch64 ]; then arch=arm64; fi
  work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
  symbols="$work/symbols.gz"
  curl -fsSL -o "$symbols" \
    "https://github.com/skraft-app/skraft/releases/download/v$version/Skraft-$version-$os-$arch.symbols.gz"
fi

python3 - "$report" "$symbols" <<'PY'
import bisect, gzip, re, subprocess, sys

addresses, names = [], []
base = 0
with gzip.open(sys.argv[2], "rt") as lines:
    for line in lines:
        address, name = line.rstrip("\n").split(" ", 1)
        # Mach-O's addresses start at the image's own, its header's.
        if name == "__mh_execute_header":
            base = int(address, 16)
            continue
        addresses.append(int(address, 16))
        names.append(name)

def name_at(offset):
    i = bisect.bisect_right(addresses, base + offset) - 1
    if i < 0:
        return "?"
    # Mach-O puts a `_` before every name.
    name = names[i][1:] if base else names[i]
    return subprocess.run(["c++filt", name], capture_output=True, text=True).stdout.strip() or name

text = open(sys.argv[1], encoding="utf-8").read()
print(re.sub(r"skraft\+0x([0-9a-f]+)", lambda m: f"{m[0]} {name_at(int(m[1], 16))}", text), end="")
PY
