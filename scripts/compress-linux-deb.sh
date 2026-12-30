#!/usr/bin/env bash
# Recompress only cargo-packager's data stream before signing. Do not extract
# or re-create the tar payload: ownership, permissions and symlinks must survive.
set -euo pipefail
[[ $# == 1 && -f "$1" ]] || { echo "Expected one DEB" >&2; exit 1; }
deb="$(realpath "$1")"
if [[ "$(ar t "$deb")" != $'debian-binary\ncontrol.tar.gz\ndata.tar.gz' ]]; then
    echo "Keeping original DEB with a different member layout"
    exit 0
fi

work="$(mktemp -d "$(dirname "$deb")/.deb-XXXXXXXX")"
trap 'rm -rf "$work"' EXIT
cd "$work"
ar p "$deb" debian-binary > debian-binary
ar p "$deb" control.tar.gz > control.tar.gz
ar p "$deb" data.tar.gz | gzip -dc > data.tar
xz -6 -T1 -c data.tar > data.tar.xz
ar rc compressed.deb debian-binary control.tar.gz data.tar.xz

ar p compressed.deb debian-binary | cmp - debian-binary
ar p compressed.deb control.tar.gz | cmp - control.tar.gz
ar p compressed.deb data.tar.xz | xz -dc | cmp - data.tar
if (( $(stat -c %s compressed.deb) < $(stat -c %s "$deb") )); then
    chmod --reference="$deb" compressed.deb
    mv compressed.deb "$deb"
fi
