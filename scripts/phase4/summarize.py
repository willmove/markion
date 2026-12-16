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
    with (root / f"{label}-caret.csv").open() as stream:
        for row in csv.DictReader(stream):
            key = f"{row['bytes']} {row['position']}"
            add(label, "caret", key, "elapsed_ns", row["elapsed_ns"])
    for row in records("startup"):
        assert row["first_byte_verified"] and row["undo_verified"]
        key = f"{row['entries']} {row['mode']}"
        for metric, value in row.items():
            if metric.endswith("_ms"):
                add(label, "startup", key, metric, value)
    for row in records("typing"):
        key = f"{row['kib']} {row['position']} {row['operation']}"
        for metric, value in row.items():
            if metric.endswith("_ms"):
                add(label, "typing", key, metric, value)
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
    for row in records("cycles"):
        for metric in ["rss_mib", "footprint_mib"]:
            add(label, "cycles", row["stage"], metric, row[metric])

out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["build", "workload", "condition", "metric", "n", "p50", "p95", "max"])
for key, values in sorted(groups.items()):
    values.sort()
    stats = [median(values), values[math.ceil(0.95 * len(values)) - 1], max(values)]
    out.writerow([*key, len(values), *(round(v, 6) for v in stats)])
