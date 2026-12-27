#!/usr/bin/env bash
# Run as an ordinary user under Xvfb with Weston, xdotool, ImageMagick and cc.
# No working physical GPU, inherited desktop services or user settings needed.
set -euo pipefail
binary="$(realpath "${1:-/usr/bin/markion}")"
work="$(mktemp -d)"
editor=
weston_pid=
cleanup() {
    if [[ -n "$editor" ]]; then
        kill -TERM "$editor" 2>/dev/null || true
        wait "$editor" 2>/dev/null || true
    fi
    if [[ -n "$weston_pid" ]]; then
        kill -TERM "$weston_pid" 2>/dev/null || true
        wait "$weston_pid" 2>/dev/null || true
    fi
    if [[ -e "$work/app.log" ]]; then tail -45 "$work/app.log"; fi
    if [[ -e "$work/weston.log" ]]; then tail -10 "$work/weston.log"; fi
    rm -rf -- "$work"
}
trap cleanup EXIT
cd "$work"
export HOME="$work" XDG_RUNTIME_DIR="$work" XDG_CACHE_HOME="$work/cache" XDG_CONFIG_HOME="$work/config"
export LANG=C.UTF-8 RUST_LOG=info NO_COLOR=1
unset WAYLAND_DISPLAY WAYLAND_SOCKET WGPU_BACKEND MARKION_SOFTWARE_VULKAN MARKION_SOFTWARE_VULKAN_ACTIVE
unset VK_ICD_FILENAMES VK_DRIVER_FILES LIBGL_ALWAYS_SOFTWARE GPUI_DEVICE_ID
ulimit -c 0
env -u DISPLAY "$binary" --diagnose >diagnostics
grep -F 'WAYLAND_DISPLAY=false DISPLAY=false' diagnostics
printf '# Linux renderer\n\nMarkdown startup check\n' > 'test document.md'

start_editor() {
    env "$@" "$binary" "$work/test document.md" >app.log 2>&1 &
    editor=$!
    for _ in {1..300}; do
        kill -0 "$editor" || return 1
        if grep -Fq 'first frame submitted' app.log; then
            grep -F 'Selected GPU adapter:' app.log
            return 0
        fi
        sleep 0.1
    done
    echo 'No first-frame confirmation' >&2
    return 1
}

check_document() {
    local window colors
    for _ in {1..100}; do
        if window="$(xdotool search --onlyvisible --limit 1 --name '^Markion - test document\.md$')" &&
            colors="$(import -window "$window" -format '%k' info:)" && (( colors > 16 )); then
            echo "Rendered test document with $colors colors"
            return 0
        fi
        sleep 0.1
    done
    echo "No non-blank document window" >&2
    return 1
}
stop_editor() {
    kill -TERM "$editor"
    wait "$editor" || [[ $? == 143 ]]
    editor=
}

# A stale Wayland environment must fall through to a working X11 desktop.
export WAYLAND_DISPLAY="$work/stale-display"
start_editor
grep -F 'Linux graphics attempt failed' app.log | grep -F Wayland
grep -F 'first frame submitted' app.log | grep -F X11
check_document
# The worker retained the original session identity even after switching
# protocols. A later launch must hand off to it and exit without a new window.
printf '# Second tab\n' > 'second.md'
timeout 10 "$binary" "$work/second.md" >forward.log 2>&1
[[ "$(grep -Fc 'starting Linux editor' forward.log)" == 1 ]]
for _ in {1..80}; do
    xdotool search --onlyvisible --name '^Markion - second\.md$' >/dev/null && break
    sleep 0.1
done
xdotool search --onlyvisible --name '^Markion - second\.md$' >/dev/null
stop_editor

# Same environment uses the successful configuration without another failed probe.
start_editor
sed -E 's/\x1B\[[0-9;]*m//g' app.log | grep -F 'starting Linux editor' | grep -F X11 | grep -F 'cached=true'
[[ "$(grep -Fc 'starting Linux editor' app.log)" == 1 ]]
stop_editor

# Exercise the native fault boundary during adapter enumeration. Scope the
# test loader to this invocation. The GL-only process never loads Vulkan.
unset WAYLAND_DISPLAY
mkdir fault
cc -shared -fPIC -x c -o fault/libvulkan.so.1 - <<'SOURCE'
#include <signal.h>
__attribute__((constructor)) static void driver_init(void) {
    signal(SIGSEGV, SIG_DFL);
    raise(SIGSEGV);
}
SOURCE
start_editor LD_LIBRARY_PATH="$work/fault"
grep -F 'Linux graphics attempt failed' app.log | grep -F SIGSEGV
grep -F 'first frame submitted' app.log | grep -F 'backend: Gl'
check_document
stop_editor

# Exercise real Wayland presentation separately, with no possible X11 fallback.
# Nested Weston provides a real wl_seat, unlike Jammy's headless backend.
weston --backend=x11-backend.so --socket=markion-test --use-pixman --idle-time=0 --no-config >weston.log 2>&1 &
weston_pid=$!
for _ in {1..100}; do
    kill -0 "$weston_pid"
    [[ -S "$work/markion-test" ]] && break
    sleep 0.1
done
[[ -S "$work/markion-test" ]]
export WAYLAND_DISPLAY=markion-test
unset DISPLAY
start_editor
grep -F 'first frame submitted' app.log | grep -F Wayland
stop_editor
echo 'PASS: automatic display recovery, document handoff, cached startup, driver crash and Wayland presentation'
