"""Windows message-path check using an isolated app and the built-in visual profiler."""
import argparse
import ctypes
from ctypes import wintypes
from datetime import datetime
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target/review"
WINDOWS = ctypes.WinDLL("user32", use_last_error=True)
CALLBACK = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
WINDOWS.EnumWindows.argtypes = CALLBACK, wintypes.LPARAM
WINDOWS.GetWindowThreadProcessId.argtypes = wintypes.HWND, ctypes.POINTER(wintypes.DWORD)
WINDOWS.GetWindowTextW.argtypes = wintypes.HWND, wintypes.LPWSTR, ctypes.c_int
WINDOWS.PostMessageW.argtypes = wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM


def window(process):
    handles = []

    @CALLBACK
    def inspect(hwnd, _):
        pid = wintypes.DWORD()
        WINDOWS.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
        if pid.value == process.pid:
            title = ctypes.create_unicode_buffer(256)
            WINDOWS.GetWindowTextW(hwnd, title, len(title))
            if title.value == "Markion - trace.md":
                handles.append(hwnd)
                return False
        return True

    deadline = time.monotonic() + 20
    while not handles and process.poll() is None and time.monotonic() < deadline:
        WINDOWS.EnumWindows(inspect, 0)
        time.sleep(.01)
    if len(handles) != 1:
        raise RuntimeError("Test file did not open in the isolated process")
    return handles[0]


def capture(binary, path):
    config = path / "roaming/Markion"
    config.mkdir(parents=True)
    (config / "config.toml").write_text(
        'language = "en"\ncheck_for_updates_on_startup = false\n[auto_save]\nenabled = false\n',
        encoding="utf-8")
    local = path / "local"
    local.mkdir()
    doc = path / "trace.md"
    para = "A quiet morning 清晨的海湾，木船缓缓靠岸。 Read and write Markdown.\n\n".encode()
    length = 1024 * 1024
    doc.write_bytes((para * (length // len(para))).ljust(length, b"a"))
    env = dict(os.environ, MARKION_PROFILE_VISUAL_INPUT="1", RUST_LOG="markion::performance=info",
               APPDATA=str(config.parent), LOCALAPPDATA=str(local))
    info = subprocess.STARTUPINFO()
    info.dwFlags = subprocess.STARTF_USESHOWWINDOW
    info.wShowWindow = 4
    sent = []
    with subprocess.Popen([binary, doc], cwd=path, startupinfo=info, env=env,
                          stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL) as process:
        try:
            hwnd = window(process)
            time.sleep(.6)
            for _ in range(34):
                owner = wintypes.DWORD()
                WINDOWS.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
                if owner.value != process.pid or process.poll() is not None:
                    raise RuntimeError("Lost ownership of test window")
                sent.append(time.time())
                if not WINDOWS.PostMessageW(hwnd, 0x102, ord("x"), 1):
                    raise ctypes.WinError(ctypes.get_last_error())
                time.sleep(.020)
            time.sleep(.5)
        finally:
            if process.poll() is None:
                process.kill()
            process.wait()
    rows = []
    for log in sorted((local / "Markion/Logs").glob("*.log")):
        for line in log.read_text(encoding="utf-8", errors="replace").splitlines():
            if "markion::performance" not in line:
                continue
            stage = re.search(r'stage="?(\w+)', line)
            kind = stage[1] if stage else "paint" if "callback to caret paint" in line else None
            if not kind:
                continue
            n = int(re.search(r"bytes=(\d+)", line)[1]) - length
            if not 1 <= n <= len(sent):
                raise ValueError(f"Unexpected byte count after {n} events")
            elapsed = int(re.search(r"elapsed_us=(\d+)", line)[1])
            cpu = re.search(r"thread_cpu_us=Some\((\d+)\)", line)
            timestamp = datetime.fromisoformat(line.split()[0]).timestamp()
            rows.append(dict(stage=kind, event=n, elapsed_us=elapsed,
                             cpu_us=int(cpu[1]) if cpu else None,
                             post_us=round((timestamp - sent[n - 1]) * 1e6)))
    if [r["event"] for r in rows if r["stage"] == "mutation_ready"] != list(range(1, 35)):
        raise RuntimeError(f"Missing committed input checkpoint. Last records {rows[-3:]}")
    assert any(row["event"] == 34 and row["stage"] == "paint" for row in rows)
    return rows


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("label", choices=["before", "after"], nargs="?")
    parser.add_argument("--compare", type=Path, help="Alternate this second binary with the first")
    args = parser.parse_args()
    if bool(args.compare) == bool(args.label):
        parser.error("Specify a label for one binary or --compare for a paired run")
    binaries = {"before": args.binary, "after": args.compare} if args.compare else {args.label: args.binary}
    trials = {label: [] for label in binaries}
    OUT.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        for i in range(6 if args.compare else 3):
            order = list(binaries) if i % 2 == 0 else list(reversed(binaries))
            for label in order:
                path = binaries[label].resolve(strict=True)
                trials[label].append(capture(path, Path(tmp) / f"{label}-{i}"))
    for label, samples in trials.items():
        (OUT / f"trace-{label}.json").write_text(json.dumps(samples), encoding="utf-8")
        print(f"{label} {len(samples)} isolated windows, {34 * len(samples)} accepted characters")
