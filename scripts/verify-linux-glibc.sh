#!/usr/bin/env bash
# Run only in a disposable Ubuntu 20.04 container with the candidate DEB installed.
set -euo pipefail
[[ "$(getconf GNU_LIBC_VERSION)" == 'glibc 2.31' ]]
shopt -s nullglob
arch="$(uname -m)"
deb_arch="$(dpkg --print-architecture)"
debs=(dist/*_"$deb_arch".deb)
images=(dist/*_"$arch".AppImage)
[[ ${#debs[@]} == 1 && ${#images[@]} == 1 ]] || {
    echo "Expected exactly one $deb_arch DEB and one $arch AppImage in dist/" >&2
    exit 1
}
deb="${debs[0]}"
image="${images[0]}"
[[ "$(dpkg-deb -f "$deb" Architecture)" == "$deb_arch" ]]
dpkg-deb -f "$deb" Depends | tr ',' '\n' | grep -Ex ' *libc6 \(>= 2\.31\) *'

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
dpkg-deb -x "$deb" "$work/deb"
cmp "$work/deb/usr/bin/markion" /usr/bin/markion
cp "$image" "$work/Markion.AppImage"
chmod 0755 "$work/Markion.AppImage"
(cd "$work" && ./Markion.AppImage --appimage-extract >/dev/null)
for root in "$work/deb" "$work/squashfs-root"; do
    test -x "$root/usr/bin/markion"
    for file in libvulkan_lvp.so libvulkan.so.1 "lvp_icd.$arch.json" VERSIONS; do
        test -s "$root/usr/lib/markion-vulkan/$file"
    done
done
python3 scripts/check-linux-glibc.py "$image" "$work/deb" "$work/squashfs-root"

# Separate homes and X servers prevent forwarding to an existing window.
test -s "/usr/share/vulkan/icd.d/lvp_icd.$arch.json"
chmod 0755 "$work"
# A plain Cargo build has no adjacent lib/markion-vulkan directory.
install -D -m 0755 /usr/bin/markion "$work/standalone/bin/markion"
runuser -u nobody -- bash scripts/test-linux-file-chooser.sh "$work/standalone/bin/markion"
# Focal updates ship a newer Mesa which misses both the eglInitialize crash
# and the GLSL 330 binding failure. Extract the original Focal drivers in
# isolation so the rest of the checks still exercise the installed stack.
install -d -m 0755 -o _apt "$work/mesa20"
(
    cd "$work/mesa20"
    mesa=20.0.4-2ubuntu1
    apt-get -o Acquire::Retries=3 download libllvm9 \
        libegl-mesa0="$mesa" libgbm1="$mesa" libglapi-mesa="$mesa" \
        libglx-mesa0="$mesa" libgl1-mesa-dri="$mesa"
    for package in *.deb; do dpkg-deb -x "$package" .; done
)
for scenario in standalone-mesa20 standalone-gl standalone-vulkan deb-system deb-auto deb-retry appimage-forced deb-disabled deb-exhausted; do
    home="$work/$scenario-home"
    install -d -m 0700 -o nobody "$home"
    runuser -u nobody -- env -i PATH=/usr/bin:/bin HOME="$home" LANG=C.UTF-8 \
        XDG_RUNTIME_DIR="$home" RUST_LOG=info WGPU_BACKEND=vulkan arch="$arch" \
        xvfb-run -a -s '-screen 0 1200x800x24' bash -es -- "$scenario" "$work" <<'SMOKE'
set -uo pipefail
cd "$HOME"
printf '# Markion on glibc 2.31\n\nMarkdown smoke test\n' > "startup test.md"
case "$1" in
    standalone-mesa20)
        unset WGPU_BACKEND
        lib="$2/mesa20/usr/lib/$arch-linux-gnu"
        VK_ICD_FILENAMES="$HOME/missing.json" LIBGL_ALWAYS_SOFTWARE=1 \
            LD_LIBRARY_PATH="$lib" LIBGL_DRIVERS_PATH="$lib/dri" \
            "$2/standalone/bin/markion" "$HOME/startup test.md" >app.log 2>&1 &
        ;;
    standalone-gl)
        # No Vulkan ICD. Exercise normal backend selection, including the
        # X11 EGL path on Mesa versions without EGL_EXT_platform_xcb.
        unset WGPU_BACKEND
        export VK_ICD_FILENAMES="$HOME/missing.json" LIBGL_ALWAYS_SOFTWARE=1
        "$2/standalone/bin/markion" "$HOME/startup test.md" >app.log 2>&1 &
        ;;
    standalone-vulkan)
        # Give the system loader a known-good ICD. The first Vulkan attempt
        # must work without an X11 EGL retry or a private loader.
        export VK_ICD_FILENAMES="/usr/lib/markion-vulkan/lvp_icd.$arch.json"
        "$2/standalone/bin/markion" "$HOME/startup test.md" >app.log 2>&1 &
        ;;
    deb-system)
        # Leave both system backends enabled. On Focal the Vulkan adapter
        # lacks attachments and the OpenGL adapter needs X11 EGL.
        unset WGPU_BACKEND
        export LIBGL_ALWAYS_SOFTWARE=1
        export VK_ICD_FILENAMES="/usr/share/vulkan/icd.d/lvp_icd.$arch.json"
        MARKION_SOFTWARE_VULKAN=0 /usr/bin/markion "$HOME/startup test.md" >app.log 2>&1 &
        ;;
    deb-retry)
        # Make the system loader find no ICD even with Mesa installed.
        export VK_ICD_FILENAMES="$HOME/missing.json"
        /usr/bin/markion "$HOME/startup test.md" >app.log 2>&1 &
        ;;
    deb-auto)
        # Default backend selection with neither a Vulkan nor an EGL vendor.
        unset WGPU_BACKEND
        export VK_ICD_FILENAMES="$HOME/missing.json" __EGL_VENDOR_LIBRARY_FILENAMES="$HOME/missing.json"
        /usr/bin/markion "$HOME/startup test.md" >app.log 2>&1 &
        ;;
    appimage-forced)
        MARKION_SOFTWARE_VULKAN=1 "$2/Markion.AppImage" --appimage-extract-and-run "$HOME/startup test.md" >app.log 2>&1 &
        ;;
    deb-disabled|deb-exhausted)
        # Avoid interactive error dialogs. The hook fails both the original
        # process and any re-exec, so an unbounded retry would time out.
        trap 'cat app.log' EXIT
        expected=1
        if [[ "$1" == deb-disabled ]]; then
            export MARKION_SOFTWARE_VULKAN=0
            expected=0
        fi
        status=0
        timeout 15 env PATH=/nonexistent MARKION_SIMULATE_RENDERER_FAILURE=1 \
            /usr/bin/markion >app.log 2>&1 || status=$?
        [[ "$status" == 1 ]]
        grep -Fq 'simulated renderer failure' app.log
        [[ "$(grep -Fc 'restarting Markion on the bundled' app.log)" == "$expected" ]]
        [[ "$(grep -Fc 'rendering with the bundled' app.log)" == "$expected" ]]
        echo "$1 stopped after $expected retries"
        exit 0
        ;;
esac
pid=$!
trap 'kill "$pid" 2>/dev/null || true; cat app.log' EXIT
for attempt in {1..30}; do
    kill -0 "$pid"
    if window="$(xdotool search --onlyvisible --limit 1 --name '^Markion - startup test\.md$')"; then
        colors="$(import -window "$window" -format '%k' info:)"
        if (( colors <= 16 )); then
            sleep 1
            continue
        fi
        if [[ "$1" == standalone-mesa20 ]]; then
            grep -Fq 'trying OpenGL via X11 EGL' app.log
            grep -Eq 'Selected GPU adapter: "llvmpipe \(LLVM 9\..*\(Gl\)' app.log
            # A misbound glyph atlas paints dots in a full-color window.
            # Count dark pixels in the document below the toolbar at 1x.
            ink="$(import -window "$window" png:- | convert - -crop '720x110+40+48' \
                -colorspace gray -threshold 50% -format '%[fx:round(w*h*(1-mean))]' info:)"
            if (( ink < 600 )); then
                echo "Waiting for readable text ($ink dark pixels)"
                sleep 1
                continue
            fi
            if grep -Eq 'GL_INVALID_|indirect-validation error|Parent device is lost' app.log; then
                echo "Unexpected graphics errors with Mesa 20.0" >&2
                exit 1
            fi
        elif [[ "$1" == standalone-gl || "$1" == deb-system ]]; then
            grep -Eq 'Selected GPU adapter: .*\(Gl\)' app.log
        else
            grep -Eq 'Selected GPU adapter: .*\(Vulkan\)' app.log
        fi
        if [[ "$1" == standalone-* || "$1" == deb-system ]]; then
            if grep -Fq 'bundled software Vulkan driver' app.log; then
                echo "Expected only system graphics drivers" >&2
                exit 1
            fi
        else
            [[ "$(grep -Fc 'rendering with the bundled software Vulkan driver' app.log)" == 1 ]]
        fi
        if [[ "$1" == standalone-vulkan || "$1" == deb-retry ]] && grep -Fq 'trying OpenGL via X11 EGL' app.log; then
            echo "Unexpected OpenGL attempt with WGPU_BACKEND=vulkan" >&2
            exit 1
        fi
        kill -0 "$pid"
        echo "$1 opened $(xdotool getwindowname "$window") ($colors colors)"
        exit 0
    fi
    sleep 1
done
echo "No non-blank $1 editor window on glibc 2.31" >&2
exit 1
SMOKE
done
