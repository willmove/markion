#!/usr/bin/env python3
"""Check GLIBC imports of the AppImage runtime and all packaged ELF files."""

import os
import re
import subprocess
import sys
from pathlib import Path


def check(path):
    with path.open("rb") as stream:
        if stream.read(4) != b"\x7fELF":
            return False
    if path.name in {"libc.so.6", "libm.so.6", "ld-linux-x86-64.so.2"}:
        sys.exit(f"{path} would bundle part of the host glibc")
    output = subprocess.check_output(
        ["readelf", "--wide", "--version-info", str(path)],
        env=dict(os.environ, LC_ALL="C"),
    ).decode("utf-8", "replace")
    # Definitions and strings inside application data aren't imports.
    needs = output.partition("Version needs section")[2]
    versions = set()
    for name in re.findall(r"\bName: GLIBC_(\S+)", needs):
        if not re.fullmatch(r"[0-9]+(?:\.[0-9]+)+", name):
            sys.exit(f"{path} requires unsupported GLIBC_{name}")
        versions.add(tuple(map(int, name.split("."))))
    if versions:
        highest = max(versions)
        version = ".".join(map(str, highest))
        print(f"{path} requires GLIBC_{version}")
        if highest > (2, 31):
            sys.exit(f"{path} exceeds glibc 2.31 (GLIBC_{version})")
    return True


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit("Expected one or more ELF files or package trees")
    for root in map(Path, sys.argv[1:]):
        if root.is_dir():
            files = (f for f in root.rglob("*") if not f.is_symlink() and f.is_file())
            if not sum(check(f) for f in files):
                sys.exit(f"No ELF files found under {root}")
        elif not check(root):
            sys.exit(f"Expected an ELF file at {root}")
