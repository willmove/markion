"""Run three macOS cycles with independent resource identities and contents."""

import argparse
import hashlib
from pathlib import Path
import re
import struct
import subprocess
import sys
import time
import zlib

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "phase4"))
import macos_runs as mac


def solid(index):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    edge = 3072
    row = bytes([0]) + bytes([25 * index, 97, 188]) * edge
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">2I5B", edge, edge, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(row * edge))
        + chunk(b"IEND", b"")
    )


def main():
    p = argparse.ArgumentParser()
    p.add_argument("task", choices=["distinct"])
    for name in ("binary", "probe", "fixtures", "out"):
        p.add_argument(name, type=lambda s: Path(s).resolve())
    mac.args = args = p.parse_args()
    args.out.mkdir(parents=True, exist_ok=False)
    data = args.out / "files"
    data.mkdir()
    start = data / "start.md"
    start.write_bytes(b"hello\n")
    for i in range(1, 4):
        (data / f"large{i}.png").write_bytes(solid(i))
        (data / f"chart{i}.md").write_text(
            f"# Chart\n\n```mermaid\ngraph LR\nA --> B --> C{i}\n```\n"
        )
    app = mac.Window(args.binary, args.out / "profile", [start])

    def snapshot(i, stage, count):
        if not mac.counters(app)[7]:
            app.key("front", "wait:500")
        tabs = [v for _, k, v in app.rows() if k == "render"][-1]
        c = mac.counters(app)
        assert tabs == count and c[7] == 1, (stage, tabs, c[7])
        pid = str(app.proc.pid)
        private = subprocess.check_output([args.probe.parent / "private", pid], text=True)
        regions, resident = map(int, private.split(","))
        report = subprocess.check_output(["footprint", "-p", pid, "-f", "bytes"], text=True)
        matched = re.findall(r"^\s*(\d+) B\s+\d+ B\s+\d+ B\s+\d+\s+(.+)$", report, re.M)
        assert matched and resident > 0
        mac.write(
            "distinct",
            dict(
                iteration=i,
                stage=stage,
                tabs=tabs,
                foreground=c[7],
                elapsed_ms=(c[0] - app.born) / 1000,
                rss_mib=c[4] / 2**20,
                footprint_mib=c[5] / 2**20,
                renders=c[8],
                regions=regions,
                raster_mib=[v for _, k, v in app.rows() if k == "raster_bytes"][-1] / 2**20,
                private_mib=resident / 2**20,
                malloc_dirty_mib=sum(int(n) for n, k in matched if k.startswith("Malloc")) / 2**20,
                graphics_dirty_mib=sum(int(n) for n, k in matched if "graphics" in k) / 2**20,
            ),
        )

    try:
        app.event("scan", app.born)
        time.sleep(2)
        snapshot(0, "start", 1)
        for i in range(1, 4):
            mac.open_peer(app, f"large{i}")
            snapshot(i, "image", 2)
            mac.open_peer(app, f"chart{i}")
            snapshot(i, "both", 3)
            app.key("cmd:13", "wait:350", "cmd:13", "wait:3000")
            snapshot(i, "closed", 1)
        time.sleep(30)
        snapshot(3, "settled", 1)
    finally:
        app.close()
    with (args.out / "files.sha256").open("w") as out:
        for path in sorted(data.glob("*")):
            print(hashlib.sha256(path.read_bytes()).hexdigest(), path.name, file=out)


if __name__ == "__main__":
    main()
