"""Run isolated matched pairs. Stop on any failure. Keep partial evidence for diagnosis."""

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

if not __debug__ or os.environ.get("PYTHONOPTIMIZE"):
    raise RuntimeError("Run the drivers with assertions enabled")
here = Path(__file__).resolve().parent
parser = argparse.ArgumentParser()
parser.add_argument("root", type=Path)
parser.add_argument("stage", choices=["fixed", "fresh", "idle", "images"])
args = parser.parse_args()
root = args.root.resolve()
raw = root / "raw"
raw.mkdir(exist_ok=True)
os.environ["MARKION_PROBE_FOCUS"] = "1"


def run(label, case, repetition, task):
    name = f"{label}-{task}-{case}-{repetition}"
    target = root / name
    dst = raw / (name + ".jsonl")
    if dst.exists():
        return
    if target.exists():
        excluded = root / ("incomplete-" + name + "-" + str(time.time_ns()))
        target.rename(excluded)
        print("Retained interrupted case", excluded.name, flush=True)
    print(time.ctime(), name, flush=True)
    if task == "idle":
        cmd = [here / "idle.py", root, label, target, case]
        result = target / "idle.jsonl"
    elif task == "images":
        cmd = [
            here.parent / "phase5/distinct.py",
            "distinct",
            root / label,
            root / "probe",
            root / "fixture",
            target,
        ]
        result = target / "distinct.jsonl"
    else:
        cmd = [
            here / "native.py",
            root,
            label,
            task,
            target,
            case,
            "--singles",
            "8",
            "--saves",
            "3",
            "--groups",
            "3",
        ]
        result = target / case / "records.jsonl"
    subprocess.run(["caffeinate", "-di", sys.executable, *cmd], check=True)
    records = [json.loads(row) for row in result.read_text().splitlines()]
    assert records and all(row.get("verified", True) for row in records)
    temp = dst.with_suffix(".tmp")
    shutil.copyfile(result, temp)
    temp.rename(dst)


for rep in range(2 if args.stage == "fixed" else 1):
    if args.stage == "images":
        cases = ["distinct"]
    elif args.stage == "idle":
        cases = ["1", "10", "30"]
    else:
        cases = ["1024-start", "100-middle", "1024-end", "100-start", "1024-middle", "100-end"]
    for i, case in enumerate(cases):
        labels = ["base", "candidate"]
        if (i + rep) % 2:
            labels.reverse()
        for label in labels:
            run(label, case, rep, args.stage)
print("passed", args.stage)
