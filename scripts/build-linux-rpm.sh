#!/usr/bin/env bash
# Build a Linux RPM from the cargo-packager DEB payload so the RPM keeps
# the exact install layout Markion's resource discovery already understands.
# cargo-packager 0.11.x cannot emit RPM directly (no PackageFormat::Rpm).
# Usage: build-linux-rpm.sh [version] [x86_64|aarch64]. CI always builds natively.
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$repo_root"

version="${1:-}"
if [[ -z "${version}" ]]; then
  version="$(sed -n 's/^version = "\([^"]*\)".*$/\1/p' packager.toml | head -n 1)"
fi
if [[ -z "${version}" ]]; then
  echo "Unable to determine package version" >&2
  exit 1
fi

arch="${2:-$(uname -m)}"
case "$arch" in
  x86_64) deb_arch=amd64 ;;
  aarch64) deb_arch=arm64 ;;
  *) echo "Unsupported RPM architecture: $arch" >&2; exit 1 ;;
esac
deb="dist/markion_${version}_${deb_arch}.deb"
if [[ ! -f "${deb}" ]]; then
  echo "DEB payload not found: ${deb}" >&2
  exit 1
fi

[[ "$(dpkg-deb -f "$deb" Architecture)" == "$deb_arch" ]] || {
  echo "Expected a $deb_arch DEB payload: $deb" >&2
  exit 1
}
workdir="$(mktemp -d)"
cleanup() { rm -rf "${workdir}"; }
trap cleanup EXIT

mkdir -p "${workdir}/payload" "${workdir}/rpmbuild"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
# Keep the RPM's system Vulkan driver selection and dependencies.
dpkg-deb --fsys-tarfile "${deb}" | tar -x --exclude=usr/lib/markion-vulkan -C "${workdir}/payload"

# Preserve the application and resource layout.
spec="${workdir}/rpmbuild/SPECS/markion.spec"
cat >"${spec}" <<EOF
Name:           markion
Version:        ${version}
Release:        1%{?dist}
Summary:        A Rust + GPUI Markdown editor with live preview, themes, and i18n
License:        MIT
URL:            https://github.com/willmove/markion
AutoReqProv:    no

# Fedora/RHEL-style runtime libraries matching packager.toml [deb] depends.
Requires:       glibc >= 2.31
Requires:       libwayland-client
Requires:       libxkbcommon
Requires:       libxkbcommon-x11
Requires:       libxcb
Requires:       vulkan-loader
Requires:       fontconfig
Requires:       alsa-lib
Requires:       glib2
# Software Vulkan fallback: mesa-vulkan-drivers (or an alternative Vulkan ICD)
# enables the app to run on llvmpipe when no hardware GPU is present. This is
# a Recommends-equivalent: strongly suggested but not strictly required.
Recommends:     mesa-vulkan-drivers

%description
Markion is a Rust + GPUI Markdown editor with live preview, themes, and i18n.

%install
mkdir -p %{buildroot}
cp -a "${workdir}/payload/." %{buildroot}/

%files
%defattr(-,root,root,-)
/
EOF

rpm_args=(--target "$arch")
if [[ "$arch" != "$(uname -m)" ]]; then
  strip_tool="$(command -v "$arch-linux-gnu-strip")"
  rpm_args+=(--define "__strip $strip_tool")
fi
rpmbuild "${rpm_args[@]}" \
  --define "_topdir ${workdir}/rpmbuild" \
  --define "_build_id_links none" \
  --buildroot "${workdir}/rpmbuild/BUILDROOT" \
  -bb "${spec}"

rpm_path="$(find "${workdir}/rpmbuild/RPMS" -type f -name '*.rpm' | head -n 1)"
if [[ -z "${rpm_path}" ]]; then
  echo "rpmbuild produced no RPM" >&2
  exit 1
fi

mkdir -p dist
# Stable release-asset name aligned with markion_<version>_x64-setup.exe.
[[ "$(rpm -qp --queryformat '%{ARCH}' "$rpm_path")" == "$arch" ]]
out="dist/markion_${version}_${arch}.rpm"
cp -f "${rpm_path}" "${out}"
echo "Wrote ${out}"
