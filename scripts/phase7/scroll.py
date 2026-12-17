"""Repeat the image paint isolation trace on a synthetic document."""

import argparse
import csv
import os
import subprocess
import sys
import time
from pathlib import Path
from types import SimpleNamespace

import native


def trace(label, variant):
    target = root / f"scroll-{label}-{variant}"
    target.mkdir()
    binary = root / label
    mac = native.mac
    mac.args = SimpleNamespace(
        binary=binary, probe=root / "probe", fixtures=root / "fixture", task="typing"
    )
    native.args = SimpleNamespace(profile="fixed")
    path = mac.copy_fixture("mixed-1024.md", target)
    mac.copy_fixture("tile.png", target)
    src = path.read_text()
    if variant == "nopic":
        src = src.replace("![", "xx")
    elif variant == "nomath":
        src = src.replace("$", "q")
    elif variant == "plain":
        src = ("Plain text word and some more. " * 21 + "\n\n") * 1600
    path.write_text(src)
    app = native.Session(binary, target / "profile", [path])
    try:
        time.sleep(0.8)
        for step in range(5):
            if step == 4:
                time.sleep(2)
            elif step:
                app.key("wheel:55:-560", "wait:430")
            writer.writerow([label, variant, step, *native.memory(app).values()])
            sys.stdout.flush()
            # These reports are local diagnostics. Do not publish their contents.
            with (target / f"fp{step}").open("w") as out:
                subprocess.run(
                    ["footprint", "-p", str(app.proc.pid), "-f", "bytes"], stdout=out, check=True
                )
            if step in (0, 1):
                with (target / f"vm{step}").open("w") as out:
                    subprocess.run(["vmmap", "-summary", str(app.proc.pid)], stdout=out, check=True)
    finally:
        app.close()
    if path.read_text() != src:
        raise RuntimeError("Fixture changed")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("root", type=Path)
    p.add_argument("label")
    p.add_argument("variant", nargs="+", choices=["original", "nopic", "nomath", "plain"])
    args = p.parse_args()
    root = args.root.resolve()
    os.environ["MARKION_PROBE_FOCUS"] = "1"
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["build", "variant", "step", "private_mib", "footprint_mib", "rss_mib"])
    for variant in args.variant:
        trace(args.label, variant)
