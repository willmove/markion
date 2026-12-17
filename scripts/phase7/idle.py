"""Observe both foreground and hidden synthetic sessions over the same intervals."""

import argparse
import time
from contextlib import ExitStack
from pathlib import Path
from types import SimpleNamespace

from native import mac, memory


def stop(app):
    if app.proc.poll() is None:
        try:
            app.close()
        finally:
            if app.proc.poll() is None:
                app.proc.terminate()
                app.proc.wait(timeout=10)


def run(n):
    tabs = sorted((mac.args.fixtures / "tabs").glob("*.md"))[:n]
    assert len(tabs) == n
    with ExitStack() as stack:
        apps = {}
        for state in ["hidden", "foreground"]:
            app = mac.Window(mac.args.binary, args.out / state, tabs)
            stack.callback(stop, app)
            apps[state] = app
            mac.wait_for(lambda app=app: any(k == "render" and v == n for _, k, v in app.rows()))
            size = tabs[-1].stat().st_size
            mac.wait_for(
                lambda app=app, size=size: any(
                    k == "changed_paint" and v == size for _, k, v in app.rows()
                )
            )
            app.key("front" if state == "foreground" else "hide")
        time.sleep(10)
        start = time.monotonic()
        previous = {}
        for i in range(args.intervals + 1):
            time.sleep(max(0, start + 5 * i - time.monotonic()))
            for state, app in apps.items():
                cur = mac.counters(app)
                assert cur[7] == int(state == "foreground"), (n, state, i)
                if i:
                    prev = previous[state]
                    seconds = (cur[0] - prev[0]) / 1e6
                    mac.write(
                        "idle",
                        dict(
                            tabs=n,
                            state=state,
                            i=i,
                            seconds=seconds,
                            cpu_pct=(cur[1] - prev[1]) / 1e7 / seconds,
                            wake=cur[2] - prev[2],
                            renders=cur[8] - prev[8],
                            foreground=cur[7],
                            energy_mj=(cur[6] - prev[6]) / 1e6 if cur[6] else None,
                            **memory(app),
                        ),
                    )
                previous[state] = cur


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("root", type=Path)
    p.add_argument("label")
    p.add_argument("out", type=Path)
    p.add_argument("tabs", type=int, choices=[1, 10, 30])
    p.add_argument("--intervals", type=int, default=12)
    args = p.parse_args()
    mac.args = SimpleNamespace(
        binary=args.root / args.label,
        fixtures=args.root / "fixture",
        probe=args.root / "probe",
        task="idle",
        out=args.out,
    )
    run(args.tabs)
