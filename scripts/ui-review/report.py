"""Summarize private native replays without paths, usernames or document content."""
from collections import defaultdict
import argparse
import gzip
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "docs/verification/desktop-ui"
DATA = ROOT / "target/review"


def distribution(samples):
    values = sorted(samples)
    if not values:
        return "0 | — | — | — | —"
    n = len(values)
    return " | ".join([str(n), *[f"{values[math.ceil(n*q)-1]/1000:.2f}" for q in (.5,.95,1)],
                       str(sum(x > 50000 for x in values))])


def report(name):
    data = json.loads((DATA / f"{name}-data/native-smoke.json").read_bytes())
    assert data["passed"]
    out = OUT / (name + ".json.gz")
    out.write_bytes(gzip.compress(json.dumps(data,separators=(",",":")).encode(), mtime=0))
    samples = defaultdict(list)
    memory = []
    cases = set()
    rounds = 0
    for r in data["observations"]:
        if "case" in r:
            assert r["exact"] and len(r["callback_us"]) == 34
            cases.add((r["kb"], r["position"], r["case"], r["round"]))
            rounds += 1
            key = f'{r["kb"]} KiB {r["position"]} {r["case"]}'
            samples[key + " callback"].extend(r["callback_us"])
            samples[key + " paint"].extend(p["elapsed_us"] for p in r["paints"] if p["kind"]=="input")
        if "frame_us" in r:
            key = r.get("menu") or f'scroll {r["scroll_px"]} px'
            samples[key].extend(r["frame_us"])
        if "tabs" in r:
            assert len(r["resident_commit"]) == 6
            ram = [f"{max(values)/1048576:.1f}" for values in zip(*r["resident_commit"])]
            memory.append(f'| {r["tabs"]} | ' + " | ".join(ram) + " |")
    assert rounds == 54 and len(memory) == 3
    assert cases == {(kb, position, case, n) for kb in (100, 1024)
                     for position in ("start", "middle", "end")
                     for case in ("single", "continuous", "dense") for n in range(3)}
    assert all(len(samples[key]) == 100 for key in ("context", "grip", "quick"))
    assert all(samples[key] for key in ("scroll 12.0 px", "scroll 64.0 px"))
    rows = [f"| {key} | {distribution(values)} |" for key, values in samples.items()]
    lines = [f"# Windows · {name}", "",
        f"All {rounds} final documents matched exactly. [Raw observations]({out.name}).",
        "Times in ms. A paint sample represents the input attached to that caret paint. "
        "Coalesced events do not produce independent frames. The callback column counts every input.", "",
        "| Case | N | P50 | P95 | Max | >50 ms |", "|---|---:|---:|---:|---:|---:|",
        *rows,"","Peak over six samples at five-second intervals, MiB.","",
        "| Tabs | Resident | Commit |","|---|---:|---:|",*memory]
    (OUT / f"{name}.md").write_text("\n".join(lines)+"\n",encoding="utf-8")
    return samples


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("labels",nargs="+")
    args=parser.parse_args()
    results=[report(name) for name in args.labels]
    if len(results)==2:
        for key,old in results[0].items():
            new=results[1][key]
            if not old or not new:
                print(key, "missing samples")
                continue
            p,q=(sorted(s)[math.ceil(len(s)*.95)-1] for s in (old,new))
            if q>p+max(2000,p*.05):
                print(key, p,q)
