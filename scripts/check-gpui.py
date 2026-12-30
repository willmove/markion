"""Rebuild Markion's five local overrides in a temporary tree, without editing them."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
VENDOR = ROOT / "vendor/gpui"
SERIES = VENDOR / "patches"


def canonical(name, data):
    # Never normalize resources such as images or fonts.
    return data.replace(b"\r\n", b"\n") if name.endswith((".rs", ".toml", ".md", ".wgsl", ".txt")) else data


def upstream(name, record, cache, fetch):
    version = record["version"]
    filename = f"{name}-{version}.crate"
    cargo = Path(os.getenv("CARGO_HOME", Path.home() / ".cargo"))
    candidates = ([cache / filename] if cache else
                  sorted((cargo / "registry/cache").glob(f"*/{filename}")))
    archive = next((p for p in candidates if p.is_file()), None)
    if archive is None and not fetch:
        raise ValueError(f"missing package {filename}, prefill cache or use --fetch")
    if archive:
        data = archive.read_bytes()
    else:
        with urllib.request.urlopen(f"https://static.crates.io/crates/{name}/{filename}", timeout=60) as response:
            data = response.read()
    if hashlib.sha256(data).hexdigest() != record["sha256"]:
        raise ValueError(f"wrong digest for {filename}")
    return data


def unpack(data, prefix, omit, directory):
    import io
    excluded = set()
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        for member in archive:
            if not member.isfile():
                continue
            path = Path(member.name).relative_to(prefix)
            if ".." in path.parts or path.is_absolute():
                raise ValueError(f"invalid package path {member.name}")
            if path.parts[0] in omit:
                excluded.add(path.parts[0])
                continue
            out = directory / path
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(canonical(path.name, archive.extractfile(member).read()))
    if set(omit) != excluded:
        raise ValueError(f"obsolete omissions {set(omit) - excluded}")


def compare(directory, deployed):
    def contents(path):
        return {item.relative_to(path).as_posix(): canonical(item.name, item.read_bytes())
                for item in path.rglob("*") if item.is_file()}
    expected, actual = contents(directory), contents(deployed)
    for key in sorted(expected.keys() | actual.keys()):
        if actual.get(key) != expected.get(key):
            reason = "extra" if key not in expected else "missing" if key not in actual else "changed"
            raise ValueError(f"{reason} file {key}")


def verify(name, record, cache=None, fetch=False, patches=SERIES, deployed=None):
    data = upstream(name, record, cache, fetch)
    with tempfile.TemporaryDirectory(prefix="markion-gpui-") as scratch:
        directory = Path(scratch)
        unpack(data, f'{name}-{record["version"]}', record["omit"], directory)
        files = record["changes"]
        if set(files) != {p.name for p in (patches / name).glob("*.patch")}:
            raise ValueError("patch inventory mismatch")
        for patch in files:
            if Path(patch).name != patch:
                raise ValueError(f"non-local patch {patch}")
            result = subprocess.run(["git", "apply", "--whitespace=nowarn", "-"],
                                    cwd=directory, input=(patches / name / patch).read_bytes(),
                                    capture_output=True)
            if result.returncode:
                raise ValueError(f'{patch}: {result.stderr.decode(errors="replace")}')
        compare(directory, deployed or VENDOR / "crates" / name)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, help="directory with the five .crate archives")
    parser.add_argument("--fetch", action="store_true", help="allow missing archives from crates.io")
    args = parser.parse_args()
    records = json.loads((SERIES / "series.json").read_text(encoding="utf-8"))
    locked = tomllib.loads((ROOT / "Cargo.lock").read_text(encoding="utf-8"))["package"]
    manifest = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    overrides = manifest["patch"]["crates-io"]
    if set(records) != {k for k in overrides if k.startswith("gpui")}:
        raise SystemExit("GPUI patch inventory does not match Cargo.toml")
    version = records["gpui"]["version"]
    for name in [*records, "gpui_platform"]:
        matches = [pkg for pkg in locked if pkg["name"] == name]
        if len(matches) != 1 or matches[0]["version"] != version:
            raise SystemExit(f"{name}: expected one locked release {version}")
        if name in records and ("source" in matches[0] or records[name]["version"] != version
                                or overrides[name] != {"path": f"vendor/gpui/crates/{name}"}):
            raise SystemExit(f"{name}: unexpected patch source or version")
    for name, record in records.items():
        try:
            verify(name, record, args.cache, args.fetch)
        except (ValueError, OSError, tarfile.TarError) as error:
            sys.exit(f"{name}: {error}")
        print(f"{name}: verified {len(record['changes'])} patches")


if __name__ == "__main__":
    main()
