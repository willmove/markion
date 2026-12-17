"""Read the raw matrices and emit distributions. No third-party packages."""

import csv
import json
import math
from pathlib import Path
from statistics import median
import sys
from collections import defaultdict

root = Path(sys.argv[1])
groups = defaultdict(list)


def add(label, workload, condition, metric, value):
    if value is not None:
        groups[(label, workload, condition, metric)].append(float(value))


def records(name):
    with (root / f"{label}-{name}.jsonl").open() as stream:
        for line in stream:
            yield json.loads(line)


for label in ["base", "after"]:
    with (root / f"{label}-model.csv").open() as stream:
        for row in csv.DictReader(stream):
            key = f"{row['bytes']} {row['position']} {row['operation']}"
            for metric in row:
                if metric.endswith("_us") or metric in ("rebuilt", "reused", "candidates"):
                    add(label, "model", key, metric, row[metric])
    for row in records("startup"):
        assert row["first_byte_verified"] and row["undo_verified"]
        key = f"{row['entries']} {row['mode']}"
        for metric, value in row.items():
            if metric.endswith("_ms"):
                add(label, "startup", key, metric, value)
    for row in records("typing"):
        key = f"{row['kib']} {row['position']} {row['operation']}"
        if row["operation"].startswith("save-"):
            assert row["verified"]
        if row["operation"].startswith("undo-"):
            assert row["restored"]
        for metric, value in row.items():
            if metric.endswith("_ms"):
                add(label, "typing", key, metric, value)
    for row in records("display"):
        key = f"{row['kib']} {row['position']} {row['operation']}"
        for metric in ["external_ms", "callback_ms", "window_ms", "changed_pixels"]:
            add(label, "display", key, metric, row.get(metric))
    duration = defaultdict(float)
    for row in records("idle"):
        key = f"{row['tabs']} {row['phase']}"
        assert row["begin_foreground"] == row["foreground"] == int(row["phase"] == "foreground")
        duration[key] += row["seconds"]
        for metric in [
            "seconds",
            "cpu_pct",
            "interrupts",
            "idle_wakeups",
            "renders",
            "rss_mib",
            "footprint_mib",
            "energy_mj",
        ]:
            add(label, "idle", key, metric, row[metric])
    assert len(duration) == 6 and all(299.8 < value < 302 for value in duration.values()), duration
    for name in ("cycles", "distinct"):
        for row in records(name):
            assert row["tabs"] == {"image": 2, "both": 3}.get(row["stage"], 1)
            for metric in row:
                if metric.endswith("_mib"):
                    add(label, name, row["stage"], metric, row[metric])
    for size in [100, 1024]:
        for position in ["start", "middle", "end"]:
            for op in ["x", "backspace", "ime-commit", "paste", "undo-ime", "undo-paste"]:
                key = f"{size} {position} {op}"
                count = 30 if op in ("x", "backspace") else 3
                assert len(groups[(label, "typing", key, "external_ms")]) == count, key
                if count == 30:
                    assert len(groups[(label, "display", key, "external_ms")]) == count, key
                    for field in (
                        "delivery_ms",
                        "mutation_ms",
                        "dispatch_ms",
                        "view_ms",
                        "paint_ms",
                    ):
                        assert len(groups[(label, "typing", key, field)]) == count, key
    for entries in [0, 15000]:
        for mode, count in [("first-process", 1), ("warm-process", 30), ("in-window", 31)]:
            key = f"{entries} {mode}"
            assert len(groups[(label, "startup", key, "edited_ms")]) == count, key

out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["build", "workload", "condition", "metric", "n", "p50", "p95", "max"])
for key, values in sorted(groups.items()):
    values.sort()
    stats = [median(values), values[math.ceil(0.95 * len(values)) - 1], max(values)]
    out.writerow([*key, len(values), *(round(v, 6) for v in stats)])
