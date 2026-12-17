"""Isolated macOS driver for the instrumented archive. Requires AX permission."""

import argparse
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import time


def now():
    return time.time_ns() // 1000


def wait_for(fn, timeout=15):
    end = time.monotonic() + timeout
    while time.monotonic() < end:
        val = fn()
        if val:
            return val
        time.sleep(0.008)
    raise RuntimeError("Timed out waiting for the application")


class Window:
    def __init__(self, binary, profile, paths, type_first=False):
        self.home = profile
        self.log = profile / "events.csv"
        config = profile / "config/markion"
        config.mkdir(parents=True)
        (config / "config.toml").write_text(
            f"""single_instance = false
check_for_updates_on_startup = false
last_update_check = "{time.strftime("%Y-%m-%dT%H:%M:%SZ",time.gmtime())}"
sidebar_visible = false
language = "en"
interface_zoom = 100
follow_system_appearance = false
theme = "Paper"
[auto_save]
enabled = false
"""
        )
        self.env = dict(
            os.environ,
            HOME=str(profile),
            CFFIXED_USER_HOME=str(profile),
            XDG_CONFIG_HOME=str(profile / "config"),
            XDG_CACHE_HOME=str(profile / "cache"),
            XDG_DATA_HOME=str(profile / "data"),
            MARKION_PROFILE_VISUAL_INPUT="1",
            MARKION_SAMPLE_LOG=str(self.log),
        )
        self.binary = binary
        self.born = now()
        self.proc = self.launch(paths)
        self.first = self.event("first_paint", self.born)
        if type_first:
            self.sent = int(self.key("front", "abc", "key:7"))
        elif args.task == "idle":
            # Idle pairs never type. Preserve the desktop's current input source.
            self.key("front")
        else:
            self.key("front", "abc")

    def launch(self, paths):
        with (self.home / "stderr.log").open("ab") as stream:
            return subprocess.Popen(
                [self.binary, *paths], cwd=self.home, env=self.env, stderr=stream, stdout=stream
            )

    def key(self, *ops):
        if self.proc.poll() is not None:
            raise RuntimeError("Process exited")
        # Idle observers must never activate a hidden or unfocused app. For
        # interactive cases, request focus before starting a new command only.
        # The sender still fails closed if focus changes during a key sequence.
        if os.environ.get("MARKION_PROBE_FOCUS") and ops[0] not in (
            "front", "sample", "hide", "input"
        ):
            ops = ("ensureFront", *ops)
        return subprocess.check_output([args.probe, str(self.proc.pid), *ops], text=True).strip()

    def rows(self):
        if not self.log.exists():
            return []
        # The native writer may be halfway through its final CSV row.
        complete = self.log.read_text().split("\n")[:-1]
        return [(int(t), k, int(v)) for t, k, v in csv.reader(complete) if v.isdecimal()]

    def event(self, kind, since):
        def read():
            return next((r for r in self.rows() if r[0] >= since and r[1] == kind), None)

        return wait_for(read)

    def close(self):
        self.key("front", "cmd:12")
        self.proc.wait(timeout=12)


def startup():
    for folder in ["0", "15000"]:
        profile = args.out / f"launch-{folder}"
        data = profile / "files"
        data.mkdir(parents=True)
        for path in (args.fixtures / folder).glob("*.md"):
            shutil.copyfile(path, data / path.name)
        source = data / "start.md"
        before = source.read_bytes()
        for i in range(args.samples):
            app = Window(args.binary, profile / f"run-{i}", [source], type_first=True)
            key = app.sent
            accept = app.event("accept", key)[0]
            paint = app.event("input", key)[0]
            scan = app.event("scan", app.born)
            body = next(
                (t for t, k, v in app.rows() if k == "changed_paint" and v == len(before)), None
            )
            app.key("cmd:1", "wait:140")
            observed = source.read_bytes()
            good = observed == b"x" + before
            if not good:
                raise RuntimeError(f"First edit mismatch {folder} {i}: {observed!r}")
            app.key("cmd:6", "wait:70", "cmd:1", "wait:140")
            wait_for(lambda: source.read_bytes() == before)
            row = dict(
                mode="first-process" if i == 0 else "warm-process",
                entries=int(folder),
                iteration=i,
                first_paint_ms=(app.first[0] - app.born) / 1000,
                file_paint_ms=(body - app.born) / 1000 if body else None,
                transport_ms=(accept - key) / 1000,
                origin_us=app.born,
                sent_us=key,
                paint_us=paint,
                sent_ms=(key - app.born) / 1000,
                accepted_ms=(accept - app.born) / 1000,
                edited_ms=(paint - app.born) / 1000,
                scan_ms=(scan[0] - app.born) / 1000,
                scanned=scan[2],
                first_byte_verified=good,
                undo_verified=True,
            )
            write("startup", row)
            app.close()
        # Use Quick Open in the isolated window to avoid personal instances.
        peers = [data / f"probe-{i}.md" for i in range(args.samples)]
        for peer in peers:
            peer.write_bytes(before)
        app = Window(args.binary, profile / "reuse", [source])
        app.event("scan", app.born)
        for i, peer in enumerate(peers):
            # Time from executing Open to painted target, excluding query entry.
            app.key("cmd:35", "wait:170", *ascii_keys(peer.stem), "wait:100")
            start = int(app.key("key:36"))
            body = app.event("body", start)[0]
            sent = int(app.key("key:7"))
            accept = app.event("accept", sent)[0]
            paint = app.event("input", sent)[0]
            app.key("cmd:1", "wait:160")
            wait_for(lambda: peer.read_bytes() == b"x" + before)
            app.key("cmd:6", "wait:100", "cmd:1", "wait:180")
            wait_for(lambda: peer.read_bytes() == before)
            write(
                "startup",
                dict(
                    mode="in-window",
                    entries=int(folder),
                    iteration=i,
                    first_paint_ms=(body - start) / 1000,
                    transport_ms=(accept - sent) / 1000,
                    origin_us=start,
                    sent_us=sent,
                    paint_us=paint,
                    sent_ms=(sent - start) / 1000,
                    accepted_ms=(accept - start) / 1000,
                    edited_ms=(paint - start) / 1000,
                    first_byte_verified=True,
                    undo_verified=True,
                ),
            )
            app.key("cmd:13", "wait:200")
        app.close()


def ascii_keys(text):
    keys = "asdfhgzxcv_bqweryt123465=97-80]ou[ip_lj'k;\\,/nm."
    return ["key:" + str(keys.index(c)) for c in text]


def write(name, row):
    with (args.out / (name + ".jsonl")).open("a") as out:
        print(json.dumps(row), file=out, flush=True)


def counters(app):
    ts, cpu, interrupts, wake, rss, footprint, energy, front = map(
        int, app.key("sample").split(",")
    )
    frames = sum(1 for t, k, v in app.rows() if k == "render")
    return [ts, cpu, interrupts, wake, rss, footprint, energy, front, frames]


def idle():
    for n in args.tabs:
        tabs = sorted((args.fixtures / "tabs").glob("*.md"))[:n]
        processes = {}
        for phase in ["background", "foreground"]:
            app = Window(args.binary, args.out / f"tabs-{n}-{phase}", tabs)
            processes[phase] = app
            wait_for(lambda: any(k == "render" and v == n for _, k, v in app.rows()))
            # One tab can still be the launch placeholder. A hidden window
            # may defer its very first document paint until shown again.
            size = tabs[-1].stat().st_size
            wait_for(lambda: any(k == "changed_paint" and v == size for _, k, v in app.rows()))
            app.key("front" if phase == "foreground" else "hide")
        time.sleep(12)
        previous = {key: counters(app) for key, app in processes.items()}
        start = time.monotonic()
        for i in range(1, 61):
            time.sleep(max(0, start + 5 * i - time.monotonic()))
            for phase, app in processes.items():
                prev = previous[phase]
                cur = counters(app)
                dt = (cur[0] - prev[0]) / 1e6
                write(
                    "idle",
                    dict(
                        tabs=n,
                        phase=phase,
                        interval=i,
                        seconds=dt,
                        foreground=cur[7],
                        begin_foreground=prev[7],
                        cpu_pct=(cur[1] - prev[1]) / 1e7 / dt,
                        interrupts=cur[2] - prev[2],
                        idle_wakeups=cur[3] - prev[3],
                        rss_mib=cur[4] / 2**20,
                        footprint_mib=cur[5] / 2**20,
                        energy_mj=(cur[6] - prev[6]) / 1e6 if cur[6] else None,
                        renders=cur[8] - prev[8],
                    ),
                )
                previous[phase] = cur
            if os.environ.get("MARKION_ABORT_IDLE_ON_BLUR") and (
                previous["foreground"][7] != 1 or previous["background"][7] != 0
            ):
                # Never salvage part of an interrupted run as a complete pair.
                break
        for app in reversed(list(processes.values())):
            app.close()


def copy_fixture(name, data):
    target = data / name
    shutil.copyfile(args.fixtures / name, target)
    return target


def open_peer(app, name):
    app.key("cmd:35", "wait:230", *ascii_keys(name), "wait:200", "key:36", "wait:1500")


def cycles():
    data = args.out / "files"
    data.mkdir()
    start = data / "start.md"
    start.write_bytes(b"hello\n")
    copy_fixture("diagram.md", data)
    copy_fixture("large.png", data)
    app = Window(args.binary, args.out / "profile", [start])
    app.event("scan", app.born)
    time.sleep(2)

    def snapshot(i, stage, count):
        tabs = [v for t, k, v in app.rows() if k == "render"][-1]
        assert tabs == count, (stage, tabs)
        c = counters(app)
        write(
            "cycles",
            dict(
                iteration=i,
                stage=stage,
                tabs=tabs,
                elapsed_ms=(c[0] - app.born) / 1000,
                rss_mib=c[4] / 2**20,
                footprint_mib=c[5] / 2**20,
                renders=c[8],
                cpu_ms=c[1] / 1e6,
            ),
        )

    snapshot(0, "start", 1)
    for i in range(1, 4):
        open_peer(app, "large")
        snapshot(i, "image", 2)
        open_peer(app, "diagram")
        snapshot(i, "both", 3)
        app.key("cmd:13", "wait:350", "cmd:13", "wait:3000")
        snapshot(i, "closed", 1)
    time.sleep(10)
    snapshot(3, "settled", 1)
    app.close()


def writing_case(kib, position):
    home = args.out / f"{kib}-{position}"
    data = home / "files"
    data.mkdir(parents=True)
    copy_fixture("tile.png", data)
    path = copy_fixture(f"mixed-{kib}.md", data)
    original = path.read_bytes()
    n = len(original)
    app = Window(args.binary, home / "profile", [path])
    wait_for(lambda: any(k == "changed_paint" and v == n for _, k, v in app.rows()))
    time.sleep(0.45)
    if position == "middle":
        chapter = original.count(b"## Section ") // 2
        app.key(
            "cmd:35",
            "wait:180",
            "shift:20",
            *ascii_keys("section"),
            "key:49",
            *ascii_keys(str(chapter)),
            "wait:180",
            "key:36",
            "wait:560",
        )
    elif position == "end":
        app.key("cmd:0", "wait:140", "cmd:0", "wait:120", "key:124", "wait:460")

    def paint(sent, length):
        def observed():
            return next(
                (t for t, k, v in app.rows() if k == "changed_paint" and t >= sent and v == length),
                None,
            )

        return wait_for(observed, 4)

    def record(op, i, sent, painted, **more):
        profile = [v for t, k, v in app.rows() if k == "input" and sent <= t <= painted + 1500]
        write(
            "typing",
            dict(
                kib=kib,
                position=position,
                offset=offset,
                operation=op,
                iteration=i,
                sent_us=sent,
                paint_us=painted,
                external_ms=(painted - sent) / 1000,
                callback_ms=profile[-1] / 1000 if len(profile) == 1 else None,
                **more,
            ),
        )

    def check_edit(inserted, command, iteration):
        # Completion is bounded by this polling interval plus the key sender.
        nonlocal offset
        save = int(app.key("cmd:1"))
        observed = wait_for(
            lambda: (content if (content := path.read_bytes()) != original else None), 5
        )
        observed_at = now()
        if offset is None:
            offset = next((j for j, (a, b) in enumerate(zip(original, observed)) if a != b), n)
            lo, hi = dict(start=(0, 0.02), middle=(0.44, 0.56), end=(0.98, 1))[position]
            assert lo * n <= offset <= hi * n, (kib, position, offset)
        assert observed == original[:offset] + inserted + original[offset:], (
            position,
            command,
            offset,
            len(observed),
        )
        time.sleep(0.18)
        undo = int(app.key("cmd:6"))
        restored = paint(undo, n)
        app.key("wait:100", "cmd:1")
        wait_for(lambda: path.read_bytes() == original)
        time.sleep(0.24)
        record("undo-" + command, iteration, undo, restored, restored=True)
        write(
            "typing",
            dict(
                kib=kib,
                position=position,
                offset=offset,
                operation="save-" + command,
                iteration=iteration,
                external_ms=(observed_at - save) / 1000,
                verified=True,
            ),
        )

    offset = None
    app.key("key:7", "wait:220")
    check_edit(b"x", "x", 0)
    # One physical key per edit, alternating with backspace. Grouping sender
    # invocations reduces overhead while retaining independent timestamps.
    ops = ["key:7", "wait:150", "key:51", "wait:150"] * args.samples
    times = [int(t) for t in app.key(*ops).splitlines()]
    assert len(times) == args.samples * 2
    for i, sent in enumerate(times):
        op = "backspace" if i % 2 else "x"
        painted = paint(sent, n + (1 - i % 2))
        assert i + 1 == len(times) or painted < times[i + 1], (op, i)
        record(op, i // 2, sent, painted)
    app.key("cmd:1", "wait:340")
    assert path.read_bytes() == original
    for i in range(args.repeats):
        sent = int(app.key("paste"))
        pasted = "paste中".encode()
        painted = paint(sent, n + len(pasted))
        check_edit(pasted, "paste", i)
        record("paste", i, sent, painted)
        app.key("ctrl:49", "wait:420")
        try:
            assert "ITABC" in app.key("input")
            times = app.key(
                *[op for key in ascii_keys("zhongwen") for op in (key, "wait:85")],
                "wait:310",
                "key:49",
                "wait:500",
            )
        finally:
            app.key("ctrl:49", "wait:400")
        assert "keylayout.ABC" in app.key("input")
        first, *_, commit = map(int, times.splitlines())
        change = paint(commit, n + len("中文".encode()))
        check_edit("中文".encode(), "ime", i)
        record("ime-commit", i, commit, change, composition_ms=(change - first) / 1000)
    app.close()


def typing():
    for kib in args.sizes:
        for position in args.positions:
            writing_case(kib, position)


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("task", choices=["startup", "idle", "typing", "cycles"])
    for name in ("binary", "probe", "fixtures", "out"):
        p.add_argument(name, type=lambda s: Path(s).resolve())
    p.add_argument("--samples", type=int, default=30)
    p.add_argument("--tabs", nargs="+", type=int, default=[1, 10, 30])
    p.add_argument("--sizes", type=int, nargs="+", default=[100, 1024])
    p.add_argument(
        "--positions",
        nargs="+",
        choices=["start", "middle", "end"],
        default=["start", "middle", "end"],
    )
    p.add_argument("--repeats", type=int, default=3)
    args = p.parse_args()
    args.out.mkdir(parents=True, exist_ok=False)
    globals()[args.task]()
