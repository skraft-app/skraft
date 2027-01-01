#!/usr/bin/env bash
# Packages a release build for macOS into dist/release/Skraft-<version>-macos-<arch>.dmg:
# Skraft.app (ad-hoc signed, not notarized; LICENSE.txt and THIRD-PARTY-LICENSES.txt in its
# Resources, the latter from cargo-about: scripts/third-party-licenses.sh; its Quick Look
# extensions in its PlugIns: scripts/build-quicklook.sh) and a link to
# /Applications to drop it on, laid out on a background by dmgbuild (packaging/macos/
# dmg-settings.py), installed in a throwaway Python environment. The executable is stripped, its
# symbols beside the image (scripts/save-symbols.sh).
#   scripts/package-macos.sh aarch64-apple-darwin   (after cargo build --release --target …)
set -euo pipefail
cd "$(dirname "$0")/.."
target="${1:?usage: package-macos.sh <target>}"
version="$(scripts/version.sh)"
arch="${target%%-*}"; [ "$arch" = "aarch64" ] && arch="arm64"
exe="target/$target/release/skraft"
[ -f "$exe" ] || { echo "no $exe: build it first" >&2; exit 1; }

work="$(mktemp -d)"; trap 'rm -rf "$work"' EXIT
app="$work/Skraft.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$exe" "$app/Contents/MacOS/skraft"
# Stripped before it is signed.
scripts/save-symbols.sh "$exe" "dist/release/Skraft-$version-macos-$arch.symbols.gz"
strip "$app/Contents/MacOS/skraft"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
cp LICENSE "$app/Contents/Resources/LICENSE.txt"
scripts/third-party-licenses.sh "$app/Contents/Resources/THIRD-PARTY-LICENSES.txt" > /dev/null

# The icon set from the 1024 px icon.
iconset="$work/Skraft.iconset"; mkdir "$iconset"
for size in 16 32 128 256 512; do
  sips -z $size $size apps/skraft/assets/app-icon.png --out "$iconset/icon_${size}x${size}.png" > /dev/null
  sips -z $((size * 2)) $((size * 2)) apps/skraft/assets/app-icon.png --out "$iconset/icon_${size}x${size}@2x.png" > /dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/Skraft.icns"

# The extensions signed first, with their entitlements; the app then, not --deep.
scripts/build-quicklook.sh "$arch" "$app"
codesign --force --sign - "$app"

python3 -m venv "$work/venv"
"$work/venv/bin/pip" install --quiet --disable-pip-version-check dmgbuild==2.0.0
mkdir -p dist/release
out="dist/release/Skraft-$version-macos-$arch.dmg"
rm -f "$out"
"$work/venv/bin/dmgbuild" -s packaging/macos/dmg-settings.py \
  -D app="$app" -D icon="$app/Contents/Resources/Skraft.icns" -D background=packaging/macos/dmg-background.png \
  "Skraft $version" "$out" > /dev/null
echo "$out"
