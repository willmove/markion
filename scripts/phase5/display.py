"""Repeat the alternating edit trace under isolated WindowServer observation."""

import argparse
import csv
import json
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "phase4"))
import macos_runs as mac


class Observed(mac.Window):
    def __init__(self, binary, profile, paths):
        super().__init__(binary, profile, paths)
        log = profile / "display.csv"
        with log.open("w") as stream:
            self.observer = subprocess.Popen(
                [mac.args.probe.parent / "display", str(self.proc.pid)], stdout=stream
            )
        mac.wait_for(lambda: log.stat().st_size > 0)

    def close(self):
        super().close()
        assert self.observer.wait(timeout=5) == 0


def collect(folder):
    with (folder / "typing.jsonl").open() as stream:
        rows = [json.loads(line) for line in stream]
    edits = [row for row in rows if row["operation"] in ("x", "backspace")]
    with (folder / "display.jsonl").open("w") as out:
        for row in edits:
            profile = folder / f"{row['kib']}-{row['position']}" / "profile"
            sent = row.pop("sent_us")
            paint = row.pop("paint_us")
            # The sender waits at least 150 ms after each event pair. Reject
            # any acquisition outside that edit's interval.
            end = sent + 150000
            with (profile / "events.frames").open() as stream:
                queued = next(
                    (
                        int(q)
                        for q, t in csv.reader(stream)
                        if int(t) == -1 and paint <= int(q) < end
                    ),
                    None,
                )
            row["window_ms"] = None
            if queued is not None:
                with (profile / "display.csv").open() as stream:
                    seen = next(
                        (
                            (int(t), int(n))
                            for t, n in csv.reader(stream)
                            if queued <= int(t) < end and int(n) > 0
                        ),
                        None,
                    )
                if seen:
                    row["window_ms"] = (seen[0] - sent) / 1000
                    row["changed_pixels"] = seen[1]
            print(json.dumps(row), file=out)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("task", choices=["display"])
    for name in ("binary", "probe", "fixtures", "out"):
        p.add_argument(name, type=lambda s: Path(s).resolve())
    p.add_argument("--sizes", type=int, nargs="+", default=[100, 1024])
    p.add_argument("--positions", nargs="+", default=["start", "middle", "end"])
    p.add_argument("--samples", type=int, default=30)
    p.set_defaults(repeats=0)
    mac.args = args = p.parse_args()
    args.out.mkdir(parents=True, exist_ok=False)
    mac.Window = Observed
    mac.typing()
    collect(args.out)


if __name__ == "__main__":
    main()
