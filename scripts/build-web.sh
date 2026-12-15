#!/usr/bin/env bash
# Builds the browser version into dist/web (served by scripts/serve-web.sh):
# the UI's wasm in pkg/, the kernel's in worker/ with the script that runs it in a web worker
# (docs/model/kernel.md), the cutting solvers' in packing/ with theirs (docs/model/packing.md), and the user guide's pages in guide/ (docs/guide.md#on-the-web).
#
# wasm-pack runs wasm-bindgen and wasm-opt every time, even on an unchanged build, and wasm-opt
# takes a while. So cargo builds first (a no-op when nothing changed), and wasm-pack runs only
# when the wasm cargo produced differs from the one the last packaging came from.
set -euo pipefail
cd "$(dirname "$0")/.."
profile="${1:-release}"
if [ "$profile" = "dev" ]; then flag="--dev"; cargo_flag=""; dir="debug"; else flag="--release"; cargo_flag="--release"; dir="release"; fi
# The CI's build leaves its paths out of the wasm (SKRAFT_REMAP_PATHS, scripts/remap-paths.sh):
# a crash's report is posted publicly. Not on a developer's machine: another build of everything.
remap=()
if [ -n "${SKRAFT_REMAP_PATHS:-}" ]; then remap=(--config "$(scripts/remap-paths.sh)"); fi

# package, its folder, the artefact cargo writes, where wasm-pack puts it, the name of its files
package() {
  local name="$1" crate="$2" artefact="$3" out="$4" files="$5"
  cargo build --lib --target wasm32-unknown-unknown $cargo_flag -p "$name" ${remap[@]+"${remap[@]}"}
  local wasm="target/wasm32-unknown-unknown/$dir/$artefact.wasm"
  local stamp="dist/web/$out/.built-from"
  local source
  source="$(shasum -a 256 "$wasm" | cut -d' ' -f1) $flag"
  if [ -f "$stamp" ] && [ "$(cat "$stamp")" = "$source" ] && [ -f "dist/web/$out/${files}_bg.wasm" ]; then
    echo "$out/ à jour : wasm-pack sauté"
    return
  fi
  wasm-pack build "$crate" --target web $flag --no-typescript --no-pack --out-dir "../../dist/web/$out" --out-name "$files" ${remap[@]+-- "${remap[@]}"}
  echo "$source" > "$stamp"
}

# The build's stamp, shown under the loading bar and in « À propos » (docs/ui/touch.md): the
# commit, then `+` and a digest of the changes not committed — which page and which wasm run.
stamp="$(git rev-parse --short HEAD)"
if ! git diff --quiet HEAD; then stamp="$stamp+$(git diff HEAD | shasum | cut -c1-6)"; fi
export SKRAFT_WEB_BUILD="$stamp"
# Under the loading bar, the version then the stamp; the version alone on a release, the build of
# its tag `v<version>` without changes, which the stamp would not tell more about.
version="$(scripts/version.sh)"
label="$version · $stamp"
if [[ "$stamp" != *+* ]] && git tag --points-at HEAD | grep -qx "v$version"; then label="$version"; fi

package skraft apps/skraft skraft_app pkg skraft
package skraft-kernel-worker apps/kernel-worker skraft_kernel_worker worker skraft_kernel_worker
package skraft-packing-worker apps/packing-worker skraft_packing_worker packing skraft_packing_worker
cp web/kernel-worker.js web/packing-worker.js web/image-worker.js web/wheel.js web/store.js web/favicon.svg web/apple-touch-icon.png dist/web/
# The loading screen's progress needs the decompressed sizes.
sed -e "s/__UI_WASM_BYTES__/$(wc -c < dist/web/pkg/skraft_bg.wasm | tr -d ' ')/" \
    -e "s/__KERNEL_WASM_BYTES__/$(wc -c < dist/web/worker/skraft_kernel_worker_bg.wasm | tr -d ' ')/" \
    -e "s/__BUILD__/$label/" \
    web/index.html > dist/web/index.html
# The user guide (docs/guide.md#on-the-web): its pages as HTML, beside the app, at /guide/.
rm -rf dist/web/guide
cargo run -q --bin skraft-guide-site -- dist/web/guide
# What the « À propos » window links to (docs/ui/interface.md#about); cargo-about is slow to run.
if [ "$profile" != "dev" ]; then
  scripts/third-party-licenses.sh dist/web/THIRD-PARTY-LICENSES.txt > /dev/null
fi
echo "dist/web prêt : scripts/serve-web.sh  →  http://localhost:8080 (--https : un téléphone, une tablette)"
