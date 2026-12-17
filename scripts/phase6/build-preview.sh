#!/bin/bash
# Build a private comparison app. Never replace an existing bundle or
# register this app as a document type handler.
set -euo pipefail
cd "$(dirname "$0")/../.."
[[ $(uname -s) == Darwin ]] || { echo "Requires macOS" >&2; exit 1; }
out=${1:-"$HOME/Applications"}
mkdir -p "$out"
dest="$out/Markion Preview.app"
if [[ -e "$dest" || -L "$dest" ]]; then
  echo "Choose another output directory. Already present: $dest" >&2
  exit 1
fi
stage=$(mktemp -d "$out/.markion-preview.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
bundle="$stage/Markion Preview.app"
contents="$bundle/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$PWD/target/preview"}
unset MARKION_UPDATE_PUBLIC_KEY
MARKION_LOCAL_PREVIEW=1 cargo build --release --locked --bin markion
install -m 755 "$CARGO_TARGET_DIR/release/markion" "$contents/MacOS/Markion Preview"
cp -R assets THIRD_PARTY_NOTICES.md "$contents/Resources/"
cp assets/markion.icns "$contents/Resources/Markion.icns"
version=$(awk '/^\[package\]/{pkg=1} pkg && /^version = / {gsub(/"/, "", $3); print $3; exit}' Cargo.toml)
[[ -n "$version" ]]
cat >"$contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Markion Preview</string>
  <key>CFBundleDisplayName</key><string>Markion Preview</string>
  <key>CFBundleIdentifier</key><string>dev.markion.preview</string>
  <key>CFBundleExecutable</key><string>Markion Preview</string>
  <key>CFBundleIconFile</key><string>Markion.icns</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
plutil -lint "$contents/Info.plist"
codesign --force --sign - --timestamp=none "$bundle"
codesign --verify --strict --verbose=2 "$bundle"
mv -n "$bundle" "$out/"
[[ ! -e "$bundle" ]]
echo "$dest"
