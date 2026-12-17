"""Native single key, sustained typing, write and viewport observations on this Mac."""

import argparse
import concurrent.futures
import csv
import json
import os
import subprocess
import sys
import time
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "phase4"))
import macos_runs as mac


class Session(mac.Window):
    def launch(self, paths):
        config = self.home / "config/markion/config.toml"
        if args.profile == "fixed":
            config.write_text("rendered_font_size = 16\n" + config.read_text())
        else:
            # Omit UI and typography overrides. Retain isolation and manual saves.
            config.write_text(
                "single_instance = false\ncheck_for_updates_on_startup = false\n"
                "[auto_save]\nenabled = false\n"
            )
        return super().launch(paths)


def timestamp(rows, name, since, stop):
    return next(t for t, k, _ in rows if since <= t < stop and k == name)


def read_pairs(path):
    with path.open() as stream:
        return [(int(t), int(v)) for t, v in csv.reader(stream)]


def ms(delta):
    return round(delta / 1000, 3)


def memory(app):
    info = mac.counters(app)
    _, private = subprocess.check_output(
        [mac.args.probe.parent / "private", str(app.proc.pid)], text=True
    ).split(",")
    return {
        "private_mib": round(int(private) / 2**20, 2),
        "footprint_mib": round(info[5] / 2**20, 2),
        "rss_mib": round(info[4] / 2**20, 2),
    }


def observe(kib, pos):
    folder = args.out / f"{kib}-{pos}"
    folder.mkdir(parents=True)
    path = mac.copy_fixture(f"mixed-{kib}.md", folder)
    mac.copy_fixture("tile.png", folder)
    old = path.read_bytes()
    n = len(old)
    sender = folder / "sender.csv"
    sender.touch(exist_ok=False)
    os.environ["MARKION_SEND_TIMES"] = str(sender)
    app = Session(mac.args.binary, folder / "profile", [path])
    probe = mac.args.probe
    out = (folder / "records.jsonl").open("w")
    offset = None

    def record(kind, **kw):
        print(
            json.dumps(
                dict(kib=kib, position=pos, profile=args.profile, offset=offset, kind=kind, **kw)
            ),
            file=out,
            flush=True,
        )

    def save(expected, index):
        nonlocal offset
        sent = int(app.key("cmd:1"))
        returned = mac.now()
        mac.wait_for(lambda: path.stat().st_size == len(expected))
        value = path.read_bytes()
        observed = mac.now()
        if offset is None:
            offset = next((i for i, (a, b) in enumerate(zip(old, value)) if a != b), n)
            lo, hi = {"start": (0, 0), "middle": (0.44, 0.56), "end": (1, 1)}[pos]
            assert lo * n <= offset <= hi * n, offset
            expected = old[:offset] + b"x" + old[offset:]
        assert value == expected, (len(value), len(expected))
        done = app.event("save_end", sent)[0]
        rows = app.rows()
        begin = timestamp(rows, "save_begin", sent, done)
        ret = timestamp(rows, "save_return", begin, done)
        stages = {
            k[:-3] + "_ms": ms(v) for t, k, v in rows if begin <= t <= ret and k.endswith("_us")
        }
        assert set(stages) == {"write_ms", "flush_ms", "replace_ms", "directory_ms"}
        record(
            "save",
            i=index,
            prepare_ms=ms(dict(read_pairs(sender))[sent]),
            dispatch_ms=ms(begin - sent),
            file_ms=ms(ret - begin),
            app_ms=ms(done - begin),
            driver_ms=ms(returned - sent),
            read_ms=ms(observed - sent),
            verified=True,
            **stages,
        )
        time.sleep(0.09)

    observer = None
    events = []
    try:
        mac.wait_for(lambda: any(k == "changed_paint" and v == n for _, k, v in app.rows()))
        time.sleep(0.4)
        size = app.key("viewport")
        if args.profile == "fixed" and size != "1180 760":
            size = app.key("resize:1180:760")
        assert size == "1180 760", size
        if pos == "middle":
            chapter = old.count(b"## Section ") // 2
            app.key(
                "cmd:35",
                "wait:180",
                "shift:20",
                *mac.ascii_keys("section"),
                "key:49",
                *mac.ascii_keys(str(chapter)),
                "wait:200",
                "key:36",
                "wait:550",
            )
        elif pos == "end":
            app.key("cmd:0", "wait:140", "cmd:0", "wait:120", "key:124", "wait:460")
        for i in range(args.saves):
            app.key("key:7", "wait:130")
            save(old + b"x" if offset is None else old[:offset] + b"x" + old[offset:], 2 * i)
            app.key("cmd:6", "wait:130")
            save(old, 2 * i + 1)
        display = folder / "pixels.csv"
        with display.open("w") as stream:
            observer = subprocess.Popen(
                [probe.parent / "display", str(app.proc.pid)], stdout=stream
            )
        mac.wait_for(lambda: display.stat().st_size)
        time.sleep(0.35)
        record("initial", viewport=size, **memory(app))
        ops = ["key:7", "wait:150", "key:51", "wait:150"] * args.singles
        single = list(map(int, app.key(*ops).splitlines()))
        assert len(single) == args.singles * 2
        for i, t in enumerate(single):
            events.append(("single", i, [t], n + (i + 1) % 2, t + 150000))
        length = n
        for j, delay in enumerate([20000, 5000]):
            for i in range(args.groups):
                times = list(map(int, app.key(f"burst:16:{delay}").splitlines()))
                assert len(times) == 16
                events.append((["paced", "burst"][j], i, times, length + 1, times[-1] + 350000))
                length += len(times)
                time.sleep(0.38)
        expected = old[:offset] + b"x" * (length - n) + old[offset:]
        save(expected, 2 * args.saves)
        record("edited", verified=True, **memory(app))
        if kib == 1024 and pos == "start":
            samples = []
            with concurrent.futures.ThreadPoolExecutor(max_workers=1) as executor:
                scrolling = executor.submit(app.key, "wheel:90:-560")
                while not scrolling.done():
                    samples.append(memory(app))
                    time.sleep(0.18)
                wheel = list(map(int, scrolling.result().splitlines()))
            assert len(wheel) == 90 and samples
            record("traversal", samples=samples)
            time.sleep(0.35)
            end = list(
                map(
                    int,
                    app.key(
                        "cmd:0", "wait:130", "cmd:0", "wait:120", "key:124", "wait:460"
                    ).splitlines(),
                )
            )[-1]
            record("bottom", **memory(app))
            app.key("key:7", "wait:180", "cmd:1", "wait:330")
            assert path.read_bytes() == expected + b"x"
            app.key("cmd:6", "wait:200", "cmd:1", "wait:260")
            assert path.read_bytes() == expected
            home = list(
                map(
                    int,
                    app.key(
                        "cmd:0", "wait:130", "cmd:0", "wait:120", "key:123", "wait:500"
                    ).splitlines(),
                )
            )[-1]
            app.key("key:7", "wait:180", "cmd:1", "wait:330")
            assert path.read_bytes() == b"x" + expected
            app.key("cmd:6", "wait:200", "cmd:1", "wait:260")
            assert path.read_bytes() == expected
            record("returned", **memory(app))
        app.close()
        assert observer.wait(timeout=6) == 0
        observer = None
        rows = app.rows()
        submitted = sorted(t for t, v in read_pairs(app.log.with_suffix(".frames")) if v == -1)
        changes = sorted(t for t, v in read_pairs(display) if v > 0)
        prep = dict(read_pairs(sender))
        for kind, i, times, first_length, stop in events:
            start = times[0]
            delivered = [
                t for t, k, _ in rows if start <= t < stop and k in ("accept", "backspace")
            ]
            assert len(delivered) == len(times), (kind, i, len(delivered))
            lengths = [(t, v) for t, k, v in rows if k == "changed_paint" and start <= t < stop]
            assert lengths and lengths[-1][1] == first_length + len(times) - 1, (kind, i, lengths)
            # Several keys can share a single paint, submission and observed frame.
            for j, (sent, accept) in enumerate(zip(times, delivered)):
                paint = next(t for t, v in lengths if v >= first_length + j and t >= accept)
                queued = next(t for t in submitted if paint <= t < stop)
                seen = next((t for t in changes if queued <= t < stop), None)
                assert sent <= accept <= paint <= queued
                mutation = timestamp(rows, "mutation_ready", accept, paint + 1)
                view = timestamp(rows, "render_begin", mutation, paint + 1)
                projection = timestamp(rows, "projected", view, paint + 1)
                model = timestamp(rows, "visual_model_ready", projection, paint + 1)
                record(
                    kind,
                    i=i,
                    j=j,
                    sent_us=sent - start,
                    accept_us=accept - start,
                    paint_us=paint - start,
                    queued_us=queued - start,
                    pixel_us=seen - start if seen else None,
                    prepare_ms=ms(prep[sent]),
                    delivery_ms=ms(accept - sent),
                    callback_ms=ms(paint - accept),
                    mutation_ms=ms(mutation - accept),
                    wait_ms=ms(view - mutation),
                    projection_ms=ms(projection - view),
                    drawing_ms=ms(paint - model),
                    app_paint_ms=ms(paint - sent),
                    submit_ms=ms(queued - sent),
                    visible_ms=ms(seen - sent) if seen else None,
                    pending=sum(t > sent for t in delivered[:j]),
                    renders=sum(k == "render" for t, k, _ in rows if start <= t < stop)
                    if j == 0
                    else None,
                )
        if kib == 1024 and pos == "start":
            view = [(t, v) for t, k, v in rows if k == "scroll" and t >= wheel[0]]
            moving = [(t, v) for t, v in view if t < wheel[-1] + 300000 and v > 0]
            assert moving
            for name, first, last in [
                ("wheel", wheel[0], wheel[-1] + 300000),
                ("end", end, end + 440000),
                ("home", home, home + 460000),
            ]:
                viewport = [(t, v) for t, v in view if first <= t < last]
                frames = [t for t in changes if first <= t < last]
                assert viewport and frames
                if name == "end":
                    assert viewport[-1][1] > moving[-1][1]
                elif name == "home":
                    assert viewport[-1][1] == 0
                gaps = [ms(b - a) for a, b in zip(frames, frames[1:])]  # noqa: RUF007 (Python 3.9)
                record(
                    name,
                    count=len(frames),
                    first_ms=ms(frames[0] - first),
                    max_row=max(v for _, v in viewport),
                    final_row=viewport[-1][1],
                    gaps_ms=gaps,
                    verified=True,
                )
    finally:
        out.close()
        if app.proc.poll() is None:
            app.proc.terminate()
            app.proc.wait(timeout=5)
        if observer is not None:
            observer.terminate()
            observer.wait(timeout=5)


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Validation requires assertions")
    parser = argparse.ArgumentParser()
    parser.add_argument("root", type=Path)
    parser.add_argument("label")
    parser.add_argument("profile", choices=["fixed", "fresh"])
    parser.add_argument("out", type=Path)
    parser.add_argument("cases", nargs="+")
    parser.add_argument("--singles", type=int, default=15)
    parser.add_argument("--groups", type=int, default=4)
    parser.add_argument("--saves", type=int, default=5)
    args = parser.parse_args()
    mac.args = SimpleNamespace(
        binary=args.root / args.label,
        fixtures=args.root / "fixture",
        probe=args.root / "probe",
        task="typing",
    )
    for case in args.cases:
        kb, pos = case.split("-")
        print(time.ctime(), args.label, args.profile, case, flush=True)
        observe(int(kb), pos)
