"""Validate paired evidence. Retain missing window observations in denominators."""

import csv
import json
import math
import sys
from collections import Counter, defaultdict
from pathlib import Path


def distribution(a):
    s = sorted(a)
    n = len(s)
    assert n and all(math.isfinite(x) and x >= 0 for x in s)
    return [n, s[(n - 1) // 2], s[math.ceil(n * 0.95) - 1], s[-1]]


def collect(folder, build):
    group = defaultdict(list)
    ids = set()
    files = sorted((folder / "raw").glob(f"{build}-*.jsonl"))
    for path in files:
        _, profile, *case, rep = path.stem.split("-")
        values = [json.loads(line) for line in path.read_text().splitlines()]
        assert values
        area = "-".join(case)
        if profile == "idle":
            assert len(values) == 24
            for r in values:
                state = r["state"]
                assert r["foreground"] == int(state == "foreground") and str(r["tabs"]) == area
                token = (profile, area, state, r["i"])
                assert token not in ids
                ids.add(token)
                for k in ("cpu_pct", "renders", "wake", "private_mib", "footprint_mib"):
                    group[profile, area, state, k].append(r[k])
            continue
        if profile == "images":
            assert len(values) == 11
            for r in values:
                token = (profile, r["stage"], r["iteration"])
                assert token not in ids and r["foreground"] == 1
                ids.add(token)
                for k in ("private_mib", "footprint_mib", "raster_mib", "malloc_dirty_mib"):
                    group[profile, area, r["stage"], k].append(r[k])
            continue
        assert profile in ("fixed", "fresh")
        expect = {"initial": 1, "edited": 1, "save": 7, "single": 16, "burst": 48, "paced": 48}
        if area == "1024-start":
            expect.update(
                {"traversal": 1, "bottom": 1, "returned": 1, "wheel": 1, "end": 1, "home": 1}
            )
        assert Counter(r["kind"] for r in values) == Counter(expect), path.name
        assert len({r["offset"] for r in values}) == 1
        for r in values:
            assert profile == r["profile"] and area == f"{r['kib']}-{r['position']}"
            kind = r["kind"]
            token = (profile, area, rep, r["offset"], kind, r.get("i"), r.get("j"))
            assert token not in ids
            ids.add(token)

            def add(metric, value, area=area, r=r, profile=profile, kind=kind):
                for key in (area, str(r["kib"]) + "-all"):
                    group[profile, key, kind, metric].append(value)

            if kind in ("burst", "paced", "single"):
                assert r["sent_us"] <= r["accept_us"] <= r["paint_us"] <= r["queued_us"]
                assert r["pixel_us"] is None or r["pixel_us"] >= r["queued_us"]
                add("missing", int(r["visible_ms"] is None))
                if r["visible_ms"] is not None:
                    add("over33", int(r["visible_ms"] > 1000 / 30))
            if kind in ("edited", "save", "wheel", "end", "home"):
                assert r["verified"]
            if kind == "initial":
                assert r["viewport"] == "1180 760"
            if kind == "traversal":
                assert r["samples"]
                for field in ("private_mib", "footprint_mib", "rss_mib"):
                    add("sampled_peak_" + field, max(x[field] for x in r["samples"]))
            if kind == "wheel":
                for value in r["gaps_ms"]:
                    add("frame_gap_ms", value)
            for key, value in r.items():
                if (
                    value is not None
                    and key != "gaps_ms"
                    and (key.endswith(("_ms", "_mib")) or key in ("pending", "renders", "count"))
                ):
                    add(key, value)
        for kind in ("paced", "burst"):
            for i in range(3):
                batch = [r for r in values if r["kind"] == kind and r["i"] == i]
                assert [r["j"] for r in batch] == list(range(16))
                assert batch[0]["sent_us"] == 0
                for key in (area, case[0] + "-all"):
                    for field in ("queued", "paint", "pixel"):
                        stamps = {r[field + "_us"] for r in batch} - {None}
                        group[profile, key, kind, "distinct_" + field].append(len(stamps))
                    group[profile, key, kind, "send_interval_ms"].extend(
                        (r["sent_us"] - l["sent_us"]) / 1000
                        for l, r in zip(batch, batch[1:])  # noqa: RUF007 (Python 3.9)
                    )
                    pixels = sorted({r["pixel_us"] for r in batch} - {None})
                    if pixels:
                        group[profile, key, kind, "first_visible_ms"].append(pixels[0] / 1000)
                    for a, b in zip(pixels, pixels[1:]):  # noqa: RUF007 (Python 3.9)
                        group[profile, key, kind, "gap_ms"].append((b - a) / 1000)
    return ids, group


def summarize(folder):
    keys, a = collect(folder, "base")
    other, b = collect(folder, "candidate")
    assert keys and keys == other and a.keys() == b.keys()
    cases = ("100-start", "100-middle", "100-end", "1024-start", "1024-middle", "1024-end")
    for label in ("base", "candidate"):
        expected = {
            f"{label}-{mode}-{case}-{i}.jsonl"
            for mode, rounds in (("fixed", 2), ("fresh", 1))
            for case in cases
            for i in range(rounds)
        }
        expected.update(f"{label}-idle-{n}-0.jsonl" for n in [1, 10, 30])
        expected.add(f"{label}-images-distinct-0.jsonl")
        assert expected == {f.name for f in (folder / "raw").glob(f"{label}-*.jsonl")}
    with (folder / "summary.csv").open("w", newline="") as out:
        writer = csv.writer(out, lineterminator="\n")
        writer.writerow(
            [
                "profile",
                "case",
                "kind",
                "metric",
                "base_n",
                "base_p50",
                "base_p95",
                "base_max",
                "new_n",
                "new_p50",
                "new_p95",
                "new_max",
                "p95_change_pct",
            ]
        )
        for key in sorted(a):
            left, right = distribution(a[key]), distribution(b[key])
            delta = round(100 * (right[2] / left[2] - 1), 2) if left[2] else ""
            writer.writerow([*key, *left, *right, delta])
    print(len(keys), "matched records per build,", len(a), "distributions")


if __name__ == "__main__":
    if not __debug__:
        raise RuntimeError("Validation requires assertions")
    summarize(Path(sys.argv[1]))
