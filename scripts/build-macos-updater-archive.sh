#!/usr/bin/env bash
# Package a verified macOS Markion.app bundle into the signed-updater .app.tar.gz
# archive and round-trip verify its code signature, architecture, staple ticket
# (when release-signed), and bundled resources.
#
# Usage: build-macos-updater-archive.sh <path-to-app> <arm64|x86_64> [version] [out-dir]

set -euo pipefail

if [[ $# -lt 2 || $# -gt 4 || ( "${2:-}" != arm64 && "${2:-}" != x86_64 ) ]]; then
    echo "Usage: $0 <path-to-app> <arm64|x86_64> [version] [out-dir]" >&2
    exit 1
fi

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
app="$1"
expected_arch="$2"
version="${3:-}"
out_dir="${4:-${repo_root}/dist}"

if [[ ! -d "$app" ]]; then
    echo "macOS app bundle not found: $app" >&2
    exit 1
fi

if [[ -z "$version" ]]; then
    version="$(sed -n 's/^version = "\([^"]*\)"/\1/p' "${repo_root}/packager.toml" | head -n 1)"
fi
if [[ -z "$version" ]]; then
    echo "Unable to determine package version" >&2
    exit 1
fi

if [[ "$expected_arch" == arm64 ]]; then
    arch_label="aarch64"
else
    arch_label="x64"
fi

mkdir -p "$out_dir"
out="${out_dir}/Markion_${version}_${arch_label}.app.tar.gz"
app_dir="$(cd "$(dirname "$app")" && pwd)"
app_name="$(basename "$app")"

# Suppress AppleDouble `._*` sidecar entries so extraction never pollutes the
# sealed bundle or invalidates `codesign --verify --deep --strict`.
COPYFILE_DISABLE=1 /usr/bin/tar -C "$app_dir" -czf "$out" "$app_name"
test -s "$out"

verify_dir="$(mktemp -d "${TMPDIR:-/tmp}/markion-app-archive.XXXXXXXX")"
cleanup() { rm -rf "$verify_dir"; }
trap cleanup EXIT

/usr/bin/tar -xzf "$out" -C "$verify_dir"
extracted="${verify_dir}/${app_name}"
test -x "${extracted}/Contents/MacOS/markion"

actual_arch="$(lipo -archs "${extracted}/Contents/MacOS/markion")"
if [[ "$actual_arch" != "$expected_arch" ]]; then
    echo "Expected a ${expected_arch} executable in ${out}, found ${actual_arch}" >&2
    exit 1
fi

codesign --verify --deep --strict --verbose=2 "$extracted"
if [[ "${MACOS_RELEASE_SIGNING:-false}" == "true" ]]; then
    signature="$(codesign -dvv "$extracted" 2>&1)"
    printf '%s\n' "$signature"
    grep -q '^Authority=Developer ID Application:' <<< "$signature"
    grep -Eq '^TeamIdentifier=[A-Z0-9]{10}$' <<< "$signature"
    grep -Eq '^CodeDirectory .*flags=0x[0-9a-f]+\([^)]*runtime' <<< "$signature"
    grep -q '^Timestamp=' <<< "$signature"
    xcrun stapler validate "$extracted"
fi

test -f "${extracted}/Contents/Resources/assets/marknice-workspace/bundle-manifest.json"
test -f "${extracted}/Contents/Resources/assets/examples/README.md"

echo "Wrote and verified macOS updater archive: ${out}"
