#!/usr/bin/env bash
# Run in linux-glibc-231.Dockerfile with the checkout and its Rust toolchain mounted.
set -euo pipefail
arch="$(uname -m)"
[[ "$arch" == x86_64 || "$arch" == aarch64 ]] || { echo "Unsupported CPU: $arch" >&2; exit 1; }
target="$arch-unknown-linux-gnu"
if [[ "$(getconf GNU_LIBC_VERSION)" != 'glibc 2.31' || "${1:-$target}" != "$target" ]] ||
    ! rustc -vV | grep -Fx "host: $target"; then
    echo "Expected a native ${1:-$target} glibc 2.31 build environment" >&2
    exit 1
fi

cargo build --locked --release
cargo test --locked --release --test linux_font_styles
cargo test --locked --release --bin markion linux_renderer::
cargo install cargo-packager --version '=0.11.8' --locked

# The launcher must be executable by all users before linuxdeploy packages it.
tools="$HOME/.cache/.cargo-packager/AppImage"
mkdir -p "$tools" "$CARGO_HOME/bin"
curl -fsSL --retry 4 "https://github.com/tauri-apps/binary-releases/releases/download/apprun-old/AppRun-$arch" \
    -o "$tools/AppRun-$arch"
curl -fsSL --retry 4 "https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-$arch.AppImage" \
    -o "$CARGO_HOME/bin/appimagetool"
chmod 0755 "$tools/AppRun-$arch" "$CARGO_HOME/bin/appimagetool"

if [[ ! -e "$HOME/vulkan" ]]; then
    CC=gcc-10 CXX=g++-10 bash scripts/build-lavapipe.sh "$HOME/vulkan"
fi
test -s "$HOME/vulkan/VERSIONS"
test -s "$HOME/vulkan/lvp_icd.$arch.json"

# Only release builds have a prepared software stack. Keep cargo-packager's
# normal local configuration usable on machines without it.
config="$(mktemp ./packager-linux-XXXXXXXX.toml)"
trap 'rm -f "$config"' EXIT
cp packager.toml "$config"
printf '\n[deb.files]\n"%s/vulkan" = "usr/lib/markion-vulkan"\n' "$HOME" >> "$config"
cargo packager --release --config "$config" --formats deb,appimage
bash scripts/compress-linux-deb.sh dist/*.deb
bash scripts/bundle-appimage-vulkan.sh dist/*.AppImage "$HOME/vulkan"
bash scripts/fix-appimage-permissions.sh dist/*.AppImage
