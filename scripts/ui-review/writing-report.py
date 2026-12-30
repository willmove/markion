"""Compare native replays and Windows character-message traces without changing the UI review."""
import argparse
from collections import defaultdict
import gzip
import json
from math import ceil
from pathlib import Path

import compare
import report

OUT = report.ROOT / "docs/verification/visual-writing"


def quantile(samples, fraction=.95):
    return sorted(samples)[ceil(len(samples) * fraction) - 1]


def native(name):
    data = report.report(name)
    groups = defaultdict(list)
    for label, values in data.items():
        if " KiB " in label:
            size, _, position, cadence, stage = label.split()
            key = f"{size} KiB {cadence} {stage}"
            groups[key].extend(values)
            if size == "1024" and cadence == "continuous":
                groups[f"{key} · {position}"].extend(values)
        else:
            groups[label].extend(values)
    return groups


def trace(name):
    raw = (report.DATA / f"trace-{name}.json").read_bytes()
    traces = json.loads(raw)
    assert len(traces) == 6
    groups = defaultdict(list)
    for trial in traces:
        assert [r["event"] for r in trial if r["stage"] == "mutation_ready"] == list(range(1, 35))
        assert any(r["stage"] == "paint" and r["event"] == 34 for r in trial)
        start = model = None
        for row in trial:
            stage, elapsed = row["stage"], row["elapsed_us"]
            if stage == "mutation_ready":
                groups["Callback to mutation ready"].append(elapsed)
            elif stage == "render_begin":
                start = elapsed
            elif stage == "visual_model_ready":
                model = elapsed
                if start is not None:
                    groups["Render begin to model ready"].append(model - start)
            elif stage == "paint":
                groups["Callback to caret paint"].append(elapsed)
                groups["Last post to caret paint (wall clock)"].append(row["post_us"])
                if model is not None:
                    groups["Model ready to caret paint"].append(elapsed - model)
                start = model = None
    (OUT / f"trace-{name}.json.gz").write_bytes(gzip.compress(raw, mtime=0))
    return groups


def table(before, after):
    assert before.keys() == after.keys()
    lines = ["| Stage | N | P50 (ms) | P95 (ms) | P95 change | Max (ms) | >50 ms |",
             "|---|---:|---:|---:|---:|---:|---:|"]
    for key, a in before.items():
        b = after[key]
        def pair(f):
            return f"{f(a)} → {f(b)}"
        def times(q):
            return pair(lambda x: f"{quantile(x, q)/1000:.3f}")
        change = quantile(b) / quantile(a) - 1
        slow = pair(lambda xs: sum(v > 50_000 for v in xs))
        lines.append(f"| {key} | {pair(len)} | {times(.5)} | {times(.95)} | "
                     f"{change:+.1%} | {times(1)} | {slow} |")
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("names", nargs=2, metavar="LABEL")
    parser.add_argument("--repeat", help="Optional replay of the second binary")
    args = parser.parse_args()
    names = args.names + ([args.repeat] if args.repeat else [])
    if any(Path(label).name != label or not label for label in names):
        parser.error("Use two replay directory names under target/review")
    OUT.mkdir(parents=True, exist_ok=True)
    report.OUT = compare.OUT = OUT
    before, after = map(native, args.names)
    repeat = native(args.repeat) if args.repeat else None
    compare.compare(names)
    metric = "1024 KiB continuous paint"
    base, final = [quantile(group[metric]) for group in (before, after)]
    lines = ["# Visual writing latency", "",
             f"Nearest rank. {args.names[0]} → {args.names[1]}. Negative deltas mean less time.",
             "", f"1 MiB continuous P95 target ≤ {base*.8/1000:.3f} ms. "
             f"Measured {final/1000:.3f} ms ({1 - final/base:.1%} reduction).",
             "", "## Native replay", "",
             "Counts for callbacks include all events. A paint contributes once even if it "
             "covers multiple events. Scroll samples are request-to-frame waits.", "",
             *table(before, after)]
    if repeat is not None:
        lines += ["", "## Repeat with the same candidate executable", "",
                  f"{args.names[0]} → {args.repeat}", "", *table(before, repeat)]
    lines += ["", "## Windows WM_CHAR", "",
              "Six isolated windows per build in alternating order, 34 events each. Intervals within a frame "
              "are computed before taking percentiles. Windows post time uses a separate "
              "wall clock and the last event represented by each paint. "
              "[Before](trace-before.json.gz) · [After](trace-after.json.gz)", "",
              *table(trace("before"), trace("after"))]
    (OUT / "latency.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
