#!/usr/bin/env bash
# Exercise GPUI's real Open and Open Folder actions on a private session bus
# without portal activation. Only the interactive Zenity selection is scripted.
set -euo pipefail
binary="$(realpath "${1:-target/debug/markion}")"
test -x "$binary"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"
mkdir -p bin '资料 2026'
printf '# Original\n' > initial.md
printf '# Selected\n' > '文档 | example.md'
printf '# Sidebar\n' > '资料 2026/selected.md'
cat > bus.conf <<'BUS'
<busconfig>
  <type>session</type>
  <listen>unix:tmpdir=/tmp</listen>
  <policy context="default">
    <allow own="*"/>
    <allow send_destination="*"/>
    <allow receive_sender="*"/>
  </policy>
</busconfig>
BUS
cat > bin/zenity <<'CHOOSER'
#!/usr/bin/env bash
set -eu
kind=file
for arg; do
    case "$arg" in
        --directory) kind=folder ;;
        --multiple|--save) exit 2 ;;
    esac
done
echo "$kind" >> "$HOME/calls"
if [[ -e "$HOME/cancel" ]]; then exit 1; fi
if [[ "$kind" == folder ]]; then
    echo "$HOME/资料 2026"
else
    echo "$HOME/文档 | example.md"
fi
CHOOSER
chmod +x bin/zenity

# Focal's FileChooser v2 accepts OpenFile but ignores "directory". It
# must never receive this request, even when the service appears mid-session.
cat > portal.py <<'PORTAL'
from pathlib import Path
from dbus import SessionBus, UInt32
from dbus.mainloop.glib import DBusGMainLoop
from dbus.service import BusName, Object, method
from gi.repository import GLib

DBusGMainLoop(set_as_default=True)
bus = SessionBus()
name = BusName("org.freedesktop.portal.Desktop", bus=bus)

class LegacyPortal(Object):
    @method("org.freedesktop.DBus.Properties", in_signature="s", out_signature="a{sv}")
    def GetAll(self, interface):
        if interface == "org.freedesktop.portal.FileChooser":
            Path("queried").touch()
        return {"version": UInt32(2)}

    @method("org.freedesktop.DBus.Properties", in_signature="ss", out_signature="v")
    def Get(self, interface, key):
        return self.GetAll(interface)[key]

    @method("org.freedesktop.portal.FileChooser", in_signature="ssa{sv}", out_signature="o")
    def OpenFile(self, parent, title, options):
        Path("unsupported-request").touch()
        raise RuntimeError("v2 does not support directory selection")

service = LegacyPortal(bus, "/org/freedesktop/portal/desktop")
Path("ready").touch()
GLib.MainLoop().run()
PORTAL

env -i PATH="$work/bin:/usr/bin:/bin" HOME="$work" LANG=C.UTF-8 \
    XDG_RUNTIME_DIR="$work" XDG_CONFIG_HOME="$work/config" RUST_LOG=info \
    WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1 \
    xvfb-run -a -s '-screen 0 1200x800x24' dbus-run-session --config-file="$work/bus.conf" \
    -- bash -es -- "$binary" <<'TEST'
set -uo pipefail
"$1" "$HOME/initial.md" >app.log 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; cat app.log' EXIT
session="$HOME/config/markion/session.toml"
wait_for() {
    for _ in {1..100}; do
        kill -0 "$pid"
        if "$@" 2>/dev/null; then return 0; fi
        sleep 0.1
    done
    echo "Timed out waiting for $*" >&2
    return 1
}
window="$(wait_for xdotool search --onlyvisible --limit 1 --name 'Markion - initial\.md$')"
xdotool windowfocus --sync "$window"
xdotool key --clearmodifiers ctrl+o
wait_for grep -Fq "active_file = \"$HOME/文档 | example.md\"" "$session"
touch cancel
xdotool key --clearmodifiers ctrl+shift+o
wait_for grep -Fxq folder calls
sleep 0.3
grep -Fq "workspace_root = \"$HOME\"" "$session"
grep -Fq "active_file = \"$HOME/文档 | example.md\"" "$session"
rm cancel
python3 portal.py &
portal=$!
wait_for test -e ready
xdotool key --clearmodifiers ctrl+shift+o
wait_for grep -Fq "workspace_root = \"$HOME/资料 2026\"" "$session"
kill "$portal"
test -e queried
test ! -e unsupported-request
diff -u <(printf 'file\nfolder\nfolder\n') calls
kill -0 "$pid"
echo "Portal-free file open, folder cancellation and FileChooser v2 workspace switch passed"
TEST
