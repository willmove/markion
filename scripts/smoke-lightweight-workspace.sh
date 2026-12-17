#!/usr/bin/env bash
# Run only on a disposable X server. Use the real app, X11 window events and
# clipboard. No user profile, desktop clipboard or tracked source is needed.
set -euo pipefail
binary=$(realpath "${1:-target/debug/markion}")
test -x "$binary"
if [[ -z "${DISPLAY:-}" || "${XAUTHORITY:-}" != *xvfb-run* ]]; then
  echo "Use xvfb-run -a -s '-screen 0 1440x900x24' bash $0" >&2
  exit 2
fi
sandbox=$(mktemp -d)
app=
wm=
cleanup() {
  result=$?
  if [[ "$result" != 0 ]]; then
    tail -80 "$sandbox/app.log" 2>/dev/null || true
    xdotool getactivewindow getwindowname 2>/dev/null || true
  fi
  for pid in "$app" "$wm"; do
    if [[ -n "$pid" ]]; then kill "$pid" 2>/dev/null || true; fi
  done
  rm -rf -- "$sandbox"
}
trap cleanup EXIT
export HOME="$sandbox/home" XDG_CONFIG_HOME="$sandbox/config" XDG_CACHE_HOME="$sandbox/cache"
export XDG_DATA_HOME="$sandbox/data" XDG_STATE_HOME="$sandbox/state" XDG_RUNTIME_DIR="$sandbox/runtime"
unset WAYLAND_DISPLAY WAYLAND_SOCKET
mkdir -m 700 -p "$HOME" "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME/markion" "$sandbox/notes"
cat >"$XDG_CONFIG_HOME/markion/config.toml" <<'CONFIG'
check_for_updates_on_startup = false
compact_interface = true
[auto_save]
enabled = false
CONFIG
for n in $(seq -w 1 634); do printf 'initial' >"$sandbox/notes/note-0$n.md"; done
first="$sandbox/notes/note-0001.md"
openbox >"$sandbox/wm.log" 2>&1 &
wm=$!
sleep 1
"$binary" "$first" >"$sandbox/app.log" 2>&1 &
app=$!
win=$(timeout 60 xdotool search --sync --onlyvisible --name '^Markion.*note-0001' | head -1)
xdotool windowactivate --sync "$win" windowsize --sync "$win" 1080 720
sleep 1
key() { xdotool key --clearmodifiers "$@"; sleep 0.25; }
title() { xdotool getwindowname "$win"; }
key ctrl+slash
key ctrl+a
xdotool type --delay 50 'phase-one'
sleep 0.5
[[ $(title) == *'*' ]]
key ctrl+s
for _ in {1..40}; do
  if [[ $(title) != *'*' ]]; then break; fi
  sleep 0.25
done
[[ $(title) != *'*' ]]
printf 'phase-one' | cmp - "$first"
echo 'PASS native typing, dirty title and byte-exact save'
printf 'external-reload' >"$first"
for _ in {1..10}; do
  sleep 1
  key ctrl+a
  key ctrl+c
  copied=$(timeout 3 xclip -o -selection clipboard || true)
  if [[ "$copied" == external-reload ]]; then break; fi
done
[[ "$copied" == external-reload ]]
echo 'PASS clean document reload verified through the X11 clipboard'
# Create the last item after startup. Only a refreshed tree can open it.
printf 'arrived-after-startup' >"$sandbox/notes/note-0635.md"
sleep 1
key ctrl+alt+f
xdotool type --delay 80 'note-'
sleep 1
height=$(xdotool getwindowgeometry --shell "$win" | awk -F= '$1 == "HEIGHT" {print $2}')
xdotool mousemove --window "$win" 96 320 click --repeat 280 --delay 16 5
sleep 1
# Allow for client-side vs window-manager decoration insets.
for offset in 70 78 86 94 62; do
  xdotool mousemove --window "$win" 96 "$((height-offset))" click 1
  sleep 0.7
  if [[ $(title) == *note-0635.md* ]]; then break; fi
done
[[ $(title) == *note-0635.md* ]]
echo 'PASS external create, file-tree filter, wheel scroll and open match 635 of 635'
kill -0 "$app"
