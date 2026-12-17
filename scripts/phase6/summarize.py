"""Validate the phase-six native evidence and generate paired nearest-rank distributions."""

import argparse
import csv
import json
import math
from collections import Counter, defaultdict
from pathlib import Path


def read(root, name):
    with (root / f"{name}.jsonl").open(encoding="utf-8") as stream:
        return [json.loads(line) for line in stream]


def distribution(values):
    values = sorted(values)
    n = len(values)
    assert n and all(math.isfinite(x) and x >= 0 for x in values)
    return n, values[(n - 1) // 2], values[math.ceil(0.95 * n) - 1], values[-1]


def collect(root, build, reverse=False):
    samples = defaultdict(list)
    identifiers = set()
    tasks = ["typing", "display", "startup"]
    if reverse:
        tasks.append("repeat-display")
    for task in tasks:
        rows = read(root, f"{build}-{task}")
        expected = Counter()
        if task == "startup":
            for entries in (0, 15000):
                for mode, count in (("first-process", 1), ("warm-process", 30), ("in-window", 31)):
                    expected[entries, mode] = count
        else:
            for kib in (100, 1024):
                for position in ("start", "middle", "end"):
                    expected[kib, position, "x"] = 30
                    expected[kib, position, "backspace"] = 30
                    if task == "typing":
                        for op in ("save-x", "undo-x", "paste", "ime-commit", "save-paste",
                                   "save-ime", "undo-paste", "undo-ime"):
                            expected[kib, position, op] = 1 if op.endswith("-x") else 3
        actual = Counter()
        for row in rows:
            if task == "startup":
                assert row["first_byte_verified"] and row["undo_verified"]
                key = row["entries"], row["mode"]
                actual[key] += 1
                identity = task, *key, row["iteration"]
                for metric in ("first_paint_ms", "length_paint_ms"):
                    samples[(task, *key, "first-key", metric)].append(row[metric])
            else:
                size = row["kib"]
                position = row["position"]
                op = row["operation"]
                actual[size, position, op] += 1
                identity = task, size, position, op, row["iteration"], row["offset"]
                if task in ("display", "repeat-display"):
                    assert row["changed_pixels"] > 0 and row["window_ms"] >= row["external_ms"]
                    metrics = ["window_ms"]
                else:
                    if op.startswith("save-"):
                        assert row["verified"]
                    if op.startswith("undo-"):
                        assert row["restored"]
                    metrics = ["external_ms"]
                    if op in ("x", "backspace"):
                        metrics += ["callback_ms", "delivery_ms", "mutation_ms", "dispatch_ms",
                                    "view_ms", "paint_ms", "submitted_ms"]
                for metric in metrics:
                    value = row[metric]
                    samples[task, size, position, op, metric].append(value)
                    samples[task, size, "all", op, metric].append(value)
                    if op in ("x", "backspace"):
                        samples[task, size, position, "keys", metric].append(value)
                        samples[task, size, "all", "keys", metric].append(value)
                    elif op.startswith(("save-", "undo-")):
                        samples[task, size, "all", op.split("-")[0], metric].append(value)
            assert identity not in identifiers, identity
            identifiers.add(identity)
        assert actual == expected, (task, actual - expected, expected - actual)
    if reverse:
        for key in list(samples):
            if key[0] != "display":
                continue
            other = ("repeat-display", *key[1:])
            samples[("combined-display", *key[1:])] = samples[key] + samples[other]
        for row in identifiers:
            if row[0] == "repeat-display":
                assert ("display", *row[1:]) in identifiers
    return identifiers, samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, help="report folder containing raw/")
    args = parser.parse_args()
    root = args.folder / "raw"
    repeats = [p.exists() for p in (root / "base-repeat-display.jsonl",
                                    root / "after-repeat-display.jsonl")]
    assert all(repeats) or not any(repeats), "incomplete reverse display comparison"
    before_keys, before = collect(root, "base", all(repeats))
    after_keys, after = collect(root, "after", all(repeats))
    assert before_keys == after_keys and before.keys() == after.keys()
    with (args.folder / "summary.csv").open("w", encoding="utf-8", newline="") as f:
        out = csv.writer(f, lineterminator="\n")
        out.writerow(["task", "KiB_or_entries", "position_or_mode", "operation", "metric",
                      "n_each", "base_p50", "base_p95", "base_max", "after_p50", "after_p95",
                      "after_max", "p95_change_pct"])
        for key in sorted(before):
            n, p50, p95, peak = distribution(before[key])
            count, median, tail, worst = distribution(after[key])
            assert n == count
            change = round(100 * (tail - p95) / p95, 2) if p95 else ""
            out.writerow([*key, n, p50, p95, peak, median, tail, worst, change])
    print(f"Matched {len(before_keys)} records per build across {len(before)} distributions")


if __name__ == "__main__":
    main()
