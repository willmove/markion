"""Join each edit to the first reported Metal submission after its paint."""

import argparse
import csv
import json
from functools import lru_cache
from pathlib import Path


@lru_cache(maxsize=8)
def trace(path):
    with (path / "events.frames").open() as f:
        frames = sorted((int(q), int(t)) for q, t in csv.reader(f))
    with (path / "events.csv").open() as f:
        events = [(int(t), kind, int(value)) for t, kind, value in csv.reader(f)]
    return frames, events


def joined(folder, kind, row):
    if "paint_us" not in row:
        return row
    sent = row.pop("sent_us")
    paint = row.pop("paint_us")
    if kind == "startup":
        run = "reuse" if row["mode"] == "in-window" else "run-" + str(row["iteration"])
        path = folder / f"launch-{row['entries']}" / run
    else:
        path = folder / f"{row['kib']}-{row['position']}" / "profile"
    frames, events = trace(path)
    origin = row.pop("origin_us", sent)
    assert origin <= sent <= paint
    if kind == "startup":
        # The startup sender times the caret callback. Its very next length
        # marker (hello plus x and LF) belongs to this frame, not the undo.
        marker, length = next((t, v) for t, k, v in events if t >= paint and k == "changed_paint")
        assert length == 7
        row["length_paint_ms"] = (marker - origin) / 1000
        paint = marker
    # No later change may occur before the attributed submission. A missing
    # presentation is not imputed from paint or from the refresh rate.
    stop = next((t for t, k, _ in events if t > paint and k == "changed_paint"), None)
    queued = next(
        (q for q, t in frames if t == -1 and paint <= q and (stop is None or q < stop)), None
    )
    row["display_ms"] = None
    if queued is not None:
        row["queue_ms"] = (queued - paint) / 1000
        row["submitted_ms"] = (queued - sent) / 1000
        presented = next((t for q, t in frames if q == queued and t >= 0), None)
        row["metal_status"] = "missing" if presented is None else "zero"
        if presented and presented >= queued:
            row["metal_status"] = "presented"
            row["metal_ms"] = (presented - queued) / 1000
            row["display_ms"] = (presented - sent) / 1000
            if kind == "startup":
                row["launch_display_ms"] = (presented - origin) / 1000

    if row.get("operation") in ("x", "backspace"):
        handler = "accept" if row["operation"] == "x" else "backspace"
        cursor = sent
        for name, label in [
            (handler, "delivery_ms"),
            ("mutation_ready", "mutation_ms"),
            ("render_begin", "dispatch_ms"),
            ("visual_model_ready", "view_ms"),
            ("changed_paint", "paint_ms"),
        ]:
            current = next((t for t, k, _ in events if cursor <= t <= paint and k == name), None)
            if current is None:
                break
            row[label] = (current - cursor) / 1000
            cursor = current
        if "paint_ms" in row:
            assert cursor == paint
    return row


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("folder", type=Path)
    parser.add_argument("kind", choices=["startup", "typing"])
    args = parser.parse_args()
    with (args.folder / (args.kind + ".jsonl")).open() as stream:
        for line in stream:
            print(json.dumps(joined(args.folder, args.kind, json.loads(line))))


if __name__ == "__main__":
    main()
