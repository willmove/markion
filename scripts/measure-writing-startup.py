"""Compare two native Windows builds from process start through the first acknowledged edit.

Usage: python scripts/measure-writing-startup.py BEFORE.exe AFTER.exe --output samples.json
The process receives a window-targeted character message. A dirty title for the intended
document acknowledges the edit. This timing ends before GPU presentation.
"""
import argparse
import ctypes
from ctypes import wintypes
from datetime import datetime
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import tempfile
import time


def make_session(folder, sibling_bytes):
    folder.mkdir()
    active = folder / "active.md"
    active.write_bytes(b"# Active\n\nWrite here.\n")
    paragraph = b"One paragraph of plain Markdown text.\n\n"
    text = (paragraph * (sibling_bytes // len(paragraph) + 1))[:sibling_bytes]
    siblings = []
    for i in range(9):
        path = folder / f"background-{i}.md"
        path.write_bytes(text)
        siblings.append(path)
    return active, siblings


def first_edit_paint(local, launch_time):
    """Optional app-side paint timestamp. Never return log text or paths."""
    deadline = time.perf_counter() + 0.5
    while time.perf_counter() < deadline:
        for path in (local / "Markion/Logs").glob("markion.*.log"):
            for line in reversed(path.read_text(encoding="utf-8", errors="replace").splitlines()):
                if "visual input callback to caret paint" in line:
                    painted = datetime.fromisoformat(line.split()[0]).timestamp()
                    if painted >= launch_time:
                        return round((painted - launch_time) * 1000, 2)
                    break
        time.sleep(0.005)
    return None


def measure(binary, scenario, active, siblings, roaming, local, *, observe_paint=False):
    settings = roaming / "Markion"
    settings.mkdir(parents=True)
    (settings / "config.toml").write_text(
        'language = "en"\ncheck_for_updates_on_startup = false\n[auto_save]\nenabled = false\n',
        encoding="utf-8",
    )
    if scenario.startswith("restore"):
        paths = [p.as_posix() for p in [*siblings, active]]
        (settings / "session.toml").write_text(
            f"workspace_root = {json.dumps(active.parent.as_posix())}\n"
            f"open_files = {json.dumps(paths)}\nactive_file = {json.dumps(paths[-1])}\n",
            encoding="utf-8",
        )
    blank = scenario in ("blank", "blank-immediate")
    expected = "Markion - Untitled.md" if blank else "Markion - active.md"
    # The baseline installs its input handler after the first untitled frame.
    # Keep the fixed margin identical for both blank timings. Separately test
    # one immediate character with no retry to expose first-frame input loss.
    input_margin = 0.050 if scenario == "blank" else 0
    # A hidden HWND can remain unpainted. Show the measured window without requesting activation.
    startup = subprocess.STARTUPINFO()
    startup.dwFlags = subprocess.STARTF_USESHOWWINDOW
    startup.wShowWindow = 4  # SW_SHOWNOACTIVATE
    command = [str(binary)]
    if scenario == "file":
        command.append(str(active))
    env = {**os.environ, "APPDATA": str(roaming), "LOCALAPPDATA": str(local)}
    if observe_paint:
        env.update(MARKION_PROFILE_VISUAL_INPUT="1", RUST_LOG="markion::performance=info")
    user = ctypes.WinDLL("user32", use_last_error=True)
    callback_type = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
    user.EnumWindows.argtypes = (callback_type, wintypes.LPARAM)
    user.GetWindowThreadProcessId.argtypes = (wintypes.HWND, ctypes.POINTER(wintypes.DWORD))
    user.GetWindowTextW.argtypes = (wintypes.HWND, wintypes.LPWSTR, ctypes.c_int)
    user.PostMessageW.argtypes = (wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM)
    title_at = None
    sent = None
    acknowledged = None
    post_failed = False
    observed_titles = set()
    launch_time = time.time()
    start = time.perf_counter()
    with subprocess.Popen(command, env=env, startupinfo=startup) as process:
        @callback_type
        def inspect(hwnd, _):
            nonlocal sent, acknowledged, post_failed, title_at
            owner = wintypes.DWORD()
            user.GetWindowThreadProcessId(hwnd, ctypes.byref(owner))
            if owner.value == process.pid:
                title = ctypes.create_unicode_buffer(512)
                user.GetWindowTextW(hwnd, title, len(title))
                observed_titles.add(title.value)
                if title.value == expected and sent is None:
                    now = time.perf_counter()
                    if title_at is None:
                        title_at = now
                    if now - title_at >= input_margin:
                        sent = now
                        post_failed = not user.PostMessageW(hwnd, 0x0102, ord("x"), 1)  # WM_CHAR
                elif sent is not None and title.value == expected + " *":
                    acknowledged = time.perf_counter()
                    return False
            return True

        try:
            while time.perf_counter() - start < 20 and process.poll() is None:
                user.EnumWindows(inspect, 0)
                if post_failed:
                    raise OSError("Could not post the character to the target process")
                expired = (scenario == "blank-immediate" and sent is not None
                           and time.perf_counter() - sent >= 0.5)
                if acknowledged is not None or expired:
                    result = dict(
                        title_ms=round((title_at - start) * 1000, 2),
                        input_ms=round((sent - start) * 1000, 2),
                        edit_ms=(round((acknowledged - start) * 1000, 2)
                                 if acknowledged is not None else None),
                    )
                    if observe_paint:
                        result["paint_ms"] = first_edit_paint(local, launch_time)
                    return result
                time.sleep(0.002)
            raise RuntimeError(f"Target did not acknowledge input in {scenario}: {binary}, "
                               f"exit={process.poll()}, sent={sent is not None}, titles={observed_titles!r}")
        finally:
            process.kill()
            process.wait()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--rounds", type=int, default=12)
    args = parser.parse_args()
    if os.name != "nt" or args.rounds < 1:
        parser.error("Requires Windows and at least one measured round")
    binaries = {"before": args.before.resolve(strict=True), "after": args.after.resolve(strict=True)}
    report = {
        "platform": platform.platform(), "processor": platform.processor(),
        "binary_sha256": {k: hashlib.sha256(p.read_bytes()).hexdigest() for k, p in binaries.items()},
        "blank_input_margin_ms": 50, "immediate_ack_deadline_ms": 500,
        "poll_seconds": 0.002, "warmup_rounds": 1, "rounds": args.rounds, "samples": [],
    }
    with tempfile.TemporaryDirectory(prefix="markion-writing-bench-") as directory:
        root = Path(directory)
        small = make_session(root / "small", 100 * 1024)
        large = make_session(root / "large", 2 * 1024 * 1024)
        for i in range(args.rounds + 1):
            order = list(binaries) if i % 2 else list(reversed(binaries))
            for scenario in ("blank", "file", "restore-100KiB", "restore-2MiB", "blank-immediate"):
                active, siblings = large if scenario == "restore-2MiB" else small
                for label in order:
                    with tempfile.TemporaryDirectory(dir=root) as profile_dir:
                        profile = Path(profile_dir)
                        values = measure(binaries[label], scenario, active, siblings,
                                         profile / "roaming", profile / "local")
                    if i:
                        row = dict(round=i, scenario=scenario, build=label, **values)
                        report["samples"].append(row)
                        print(json.dumps(row), flush=True)
    args.output.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
