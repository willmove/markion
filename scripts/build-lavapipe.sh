#!/usr/bin/env bash
# Build the software Vulkan stack bundled in the Linux DEB and AppImage: Mesa's
# lavapipe driver (statically linked against LLVM so it carries no libLLVM
# dependency) plus the Khronos Vulkan loader.
#
# Markion uses this stack when the system graphics configuration
# cannot initialize GPUI's renderer or the user forces software Vulkan.
# See src/app/renderer_fallback.rs.
#
# Usage: build-lavapipe.sh <output-dir>
#
# Output layout (copied verbatim into <root>/usr/lib/markion-vulkan/):
#   libvulkan.so.1          Vulkan loader
#   libvulkan_lvp.so        lavapipe ICD
#   lvp_icd.<arch>.json     ICD manifest with a manifest-relative library path
#   lib*.so.*               small X11/terminfo libraries the ICD needs that the
#                           AppImage excludelist does not guarantee on the host
#   licenses/               license texts of every bundled component
#   VERSIONS                component versions, for diagnostics
#
# See linux-glibc-231.Dockerfile for the Focal dependencies.

set -euo pipefail

MESA_VERSION="24.3.4"
MESA_SHA256="e641ae27191d387599219694560d221b7feaa91c900bcec46bf444218ed66025"
VULKAN_LOADER_VERSION="1.3.296"
LIBDRM_VERSION=2.4.123
WAYLAND_PROTOCOLS=1.38
MESON_VERSION="1.5.2"
LLVM_CONFIG="${LLVM_CONFIG:-llvm-config-15}"

if [[ $# -ne 1 ]]; then
    echo "Usage: $0 <output-dir>" >&2
    exit 1
fi

out_dir="$(realpath -m "$1")"
work_dir="$(mktemp -d)"
cleanup() {
    rm -rf "$work_dir"
}
trap cleanup EXIT

jobs="$(nproc)"
arch="$(uname -m)"
multiarch="$(gcc -print-multiarch)"
icd="lvp_icd.$arch.json"
llvm_config_path="$(command -v "$LLVM_CONFIG")"
llvm_version="$("$llvm_config_path" --version)"

echo "Building lavapipe: Mesa $MESA_VERSION, LLVM $llvm_version, Vulkan loader $VULKAN_LOADER_VERSION"

python3 -m venv "$work_dir/venv"
# Focal's CMake predates the loader's minimum version.
"$work_dir/venv/bin/pip" install --quiet "meson==$MESON_VERSION" cmake==3.31.6 mako pyyaml packaging
export PATH="$work_dir/venv/bin:$PATH"
meson="$work_dir/venv/bin/meson"

cd "$work_dir"
# Verify cached sources too. Each archive extracts into its own directory.
fetch_source() {
    local url="$1" sha="$2" archive="$HOME/.cache/markion-vulkan/$2"
    mkdir -p "$(dirname "$archive")"
    if [[ ! -f "$archive" ]]; then
        curl -fsSL --retry 4 -o "$work_dir/download" "$url"
        echo "$sha  $work_dir/download" | sha256sum -c -
        mv "$work_dir/download" "$archive"
    fi
    echo "$sha  $archive" | sha256sum -c -
    tar -xf "$archive"
}

fetch_source "https://archive.mesa3d.org/mesa-$MESA_VERSION.tar.xz" "$MESA_SHA256"
fetch_source "https://dri.freedesktop.org/libdrm/libdrm-$LIBDRM_VERSION.tar.xz" \
    a2b98567a149a74b0f50e91e825f9c0315d86e7be9b74394dae8b298caadb79e
fetch_source "https://gitlab.freedesktop.org/wayland/wayland-protocols/-/releases/$WAYLAND_PROTOCOLS/downloads/wayland-protocols-$WAYLAND_PROTOCOLS.tar.xz" \
    ff17292c05159d2b20ce6cacfe42d7e31a28198fa1429a769b03af7c38581dbe

# Mesa needs newer DRM headers than Focal supplies. Link the core archive
# privately so the installed graphics stack still uses the host's libdrm.
"$meson" setup drm-build "libdrm-$LIBDRM_VERSION" --prefix="$work_dir/drm" --libdir=lib \
    -Ddefault_library=static -Dauto_features=disabled -Dtests=false
"$meson" install -C drm-build

# Mesa consumes the XML directly. Use the matching system scanner and client
# headers so generated bindings never import Wayland 1.20 marshal functions.
export PKG_CONFIG_PATH="$work_dir/drm/lib/pkgconfig"
sed -e "s|@abs_top_srcdir@|$work_dir/wayland-protocols-$WAYLAND_PROTOCOLS|" \
    -e "s/@WAYLAND_PROTOCOLS_VERSION@/$WAYLAND_PROTOCOLS/" \
    "wayland-protocols-$WAYLAND_PROTOCOLS/wayland-protocols-uninstalled.pc.in" \
    > "$PKG_CONFIG_PATH/wayland-protocols.pc"

cat > llvm.ini <<EOF
[binaries]
llvm-config = '$llvm_config_path'
EOF

# Only lavapipe is built. LLVM is linked statically, and every optional host
# dependency that is not needed to rasterize into an X11/Wayland window is
# disabled, so the resulting ICD only needs libraries every desktop has.
"$meson" setup mesa-build "mesa-$MESA_VERSION" \
    --native-file llvm.ini \
    --wrap-mode=nodownload \
    -Dbuildtype=release \
    -Db_ndebug=true \
    -Dprefix=/usr \
    -Dplatforms=x11,wayland \
    -Dgallium-drivers= \
    -Dvulkan-drivers=swrast \
    -Dvulkan-layers= \
    -Dllvm=enabled \
    -Dshared-llvm=disabled \
    -Dopengl=false \
    -Dglx=disabled \
    -Degl=disabled \
    -Dgbm=disabled \
    -Dgles1=disabled \
    -Dgles2=disabled \
    -Dtools= \
    -Dvideo-codecs= \
    -Dbuild-tests=false \
    -Dvalgrind=disabled \
    -Dlibunwind=disabled \
    -Dlmsensors=disabled \
    -Dxmlconfig=disabled \
    -Dzstd=disabled
ninja -C mesa-build -j "$jobs" \
    src/gallium/targets/lavapipe/libvulkan_lvp.so \
    "src/gallium/targets/lavapipe/$icd"

lvp_api_version="$(python3 - "mesa-build/src/gallium/targets/lavapipe/$icd" <<'PY'
import json, sys
print(json.load(open(sys.argv[1]))["ICD"]["api_version"])
PY
)"

fetch_source "https://codeload.github.com/KhronosGroup/Vulkan-Headers/tar.gz/refs/tags/v$VULKAN_LOADER_VERSION" \
    e204e0b3c19f622d197df945737f5db913d6621830999b8578d34e80a7c90585
fetch_source "https://codeload.github.com/KhronosGroup/Vulkan-Loader/tar.gz/refs/tags/v$VULKAN_LOADER_VERSION" \
    682d5323cf31308402c888599b375ebf15810f95d6d1a08ad2f525766becf99b
mv "Vulkan-Headers-$VULKAN_LOADER_VERSION" vulkan-headers
mv "Vulkan-Loader-$VULKAN_LOADER_VERSION" vulkan-loader
cmake -S vulkan-headers -B vulkan-headers/build -G Ninja \
    -DCMAKE_INSTALL_PREFIX="$work_dir/vulkan-headers-install" >/dev/null
cmake --build vulkan-headers/build --target install >/dev/null
cmake -S vulkan-loader -B vulkan-loader/build -G Ninja \
    -DCMAKE_BUILD_TYPE=Release \
    -DVULKAN_HEADERS_INSTALL_DIR="$work_dir/vulkan-headers-install" \
    -DBUILD_TESTS=OFF \
    -DBUILD_WSI_XCB_SUPPORT=ON \
    -DBUILD_WSI_XLIB_SUPPORT=ON \
    -DBUILD_WSI_WAYLAND_SUPPORT=ON \
    -DUPDATE_DEPS=OFF >/dev/null
cmake --build vulkan-loader/build -j "$jobs" >/dev/null

rm -rf "$out_dir"
mkdir -p "$out_dir/licenses"
install -m 0644 mesa-build/src/gallium/targets/lavapipe/libvulkan_lvp.so "$out_dir/libvulkan_lvp.so"
install -m 0644 "$(readlink -f vulkan-loader/build/loader/libvulkan.so.1)" "$out_dir/libvulkan.so.1"
strip --strip-unneeded "$out_dir/libvulkan_lvp.so" "$out_dir/libvulkan.so.1"

# Every shared library the stack needs is either provided by the host (it is on
# the AppImage excludelist, https://github.com/AppImage/pkg2appimage/blob/master/excludelist,
# so bundling it would be wrong) or bundled next to the ICD. An unclassified
# dependency fails the build instead of silently relying on the host.
host_libs=" libc.so.6 libm.so.6 libdl.so.2 libpthread.so.0 librt.so.1 ld-linux-x86-64.so.2 ld-linux-aarch64.so.1 libgcc_s.so.1 libstdc++.so.6 \
libz.so.1 libdrm.so.2 libxcb.so.1 libX11-xcb.so.1 libxcb-dri3.so.0 libwayland-client.so.0 "
bundled_libs=" libtinfo.so.6 libatomic.so.1 libxcb-randr.so.0 libxcb-present.so.0 libxcb-xfixes.so.0 \
libxcb-sync.so.1 libxcb-shm.so.0 libxshmfence.so.1 "
for lib in "$out_dir/libvulkan_lvp.so" "$out_dir/libvulkan.so.1"; do
    for needed in $(readelf -d "$lib" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'); do
        if [[ "$host_libs" == *" $needed "* ]]; then
            continue
        elif [[ "$bundled_libs" == *" $needed "* ]]; then
            [[ -f "$out_dir/$needed" ]] && continue
            source_path="$(ldconfig -p | awk -v name="$needed" -v abi="/$multiarch/" '$1 == name && index($NF, abi) && !found++ { print $NF }')"
            real_path="$(readlink -f "$source_path")"
            install -m 0644 "$real_path" "$out_dir/$needed"
            package="$(dpkg -S "*/$(basename "$real_path")" | head -n 1 | cut -d: -f1)"
            install -m 0644 "/usr/share/doc/$package/copyright" "$out_dir/licenses/$package-copyright.txt"
        else
            echo "ERROR: $(basename "$lib") needs $needed, which is neither host-provided nor bundled" >&2
            exit 1
        fi
    done
done

# A library_path containing a directory separator is resolved relative to the
# manifest, which keeps the ICD valid at whatever path the AppImage mounts.
cat > "$out_dir/$icd" <<EOF
{
    "file_format_version": "1.0.1",
    "ICD": {
        "library_path": "./libvulkan_lvp.so",
        "api_version": "$lvp_api_version"
    }
}
EOF

install -m 0644 /usr/share/doc/libdrm2/copyright "$out_dir/licenses/libdrm-copyright.txt"
install -m 0644 "mesa-$MESA_VERSION/docs/license.rst" "$out_dir/licenses/mesa-license.rst"
install -m 0644 vulkan-loader/LICENSE.txt "$out_dir/licenses/vulkan-loader-LICENSE.txt"
llvm_license="/usr/share/doc/llvm-${llvm_version%%.*}/copyright"
if [[ -f "$llvm_license" ]]; then
    install -m 0644 "$llvm_license" "$out_dir/licenses/llvm-copyright.txt"
fi

cat > "$out_dir/VERSIONS" <<EOF
mesa=$MESA_VERSION
libdrm=$LIBDRM_VERSION
wayland-protocols=$WAYLAND_PROTOCOLS
llvm=$llvm_version
vulkan-loader=$VULKAN_LOADER_VERSION
lavapipe-api-version=$lvp_api_version
EOF

echo "lavapipe stack written to $out_dir:"
ls -l "$out_dir"
