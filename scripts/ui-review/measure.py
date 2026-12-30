"""Disposable native replay. Pass a git archive extracted under target/review, never a checkout."""
import argparse
import importlib.util
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target" / "review"


def prepare(src):
    # Only modify a throwaway export. The real native smoke handler is not changed.
    if src.parent != OUT or (src / ".git").exists() or src.is_symlink():
        raise ValueError("Use an isolated source export under target/review")
    smoke = src / "src/app/native_smoke.rs"
    s = smoke.read_text(encoding="utf-8")
    s = s[:s.index("async fn replay(")]
    s = s.replace("        let original_clipboard = cx.read_from_clipboard();", "")
    s = s.replace("        window.activate_window();", "")
    s = s[:s.index("                cx.write_to_clipboard(")] + s[s.index("                cx.quit();"):]
    s = s.replace("use markion::selection::{CellSelectionAxis, SelectionState};", "")
    s += Path(__file__).with_name("replay.rs").read_text(encoding="utf-8")
    smoke.write_text(s, encoding="utf-8")
    picker = src / "src/app/quick_open.rs"
    q = picker.read_text(encoding="utf-8").replace("    fn leave_picker(", "    pub(super) fn leave_picker(")
    picker.write_text(q, encoding="utf-8")


def run(src, reuse=None):
    if src.parent != OUT:
        raise ValueError("Expected a label under target/review")
    directory = OUT / (src.name + "-data")
    directory.mkdir(exist_ok=False)
    target = OUT / "build"
    env = dict(os.environ, CARGO_TARGET_DIR=str(target))
    if reuse:
        source = (OUT / (reuse + "-data") / "markion.exe").resolve(strict=True)
        if source.parent.parent != OUT:
            raise ValueError("Expected a previously measured build under target/review")
    else:
        prepare(src)
        subprocess.run(["cargo", "build", "--offline", "--locked", "--release", "--bin", "markion"],
                       check=True, cwd=src, env=env)
        source = target / "release/markion.exe"
    binary = directory / "markion.exe"
    shutil.copyfile(source, binary)
    settings = directory / "roaming/Markion"
    settings.mkdir(parents=True)
    (directory / "local").mkdir()
    (settings / "config.toml").write_text(
        'language = "en"\ncheck_for_updates_on_startup = false\n[auto_save]\nenabled = false\n',
        encoding="utf-8")
    env.update(APPDATA=str(settings.parent), LOCALAPPDATA=str(directory / "local"),
               MARKION_NATIVE_SMOKE_DIR=str(directory), MARKION_PROFILE_VISUAL_INPUT="1")
    info = subprocess.STARTUPINFO()
    info.dwFlags = subprocess.STARTF_USESHOWWINDOW
    info.wShowWindow = 4  # render without requesting foreground keyboard focus
    start = time.perf_counter()
    subprocess.run([binary], env=env, cwd=directory, startupinfo=info, timeout=900, check=True)
    data = json.loads((directory / "native-smoke.json").read_text(encoding="utf-8"))
    print(time.perf_counter() - start, data["passed"], data.get("error"))
    if not data["passed"]:
        raise SystemExit(1)


def startup(before, after, output):
    spec = importlib.util.spec_from_file_location("startup", ROOT / "scripts/measure-writing-startup.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    samples = []
    # A profile-cold launch followed by a warm repeat. Do not flush system
    # page caches or touch the user's real session. Background files are shared
    # and immutable; the dirty input is never saved by the probe.
    with tempfile.TemporaryDirectory(dir=OUT) as scratch:
        root = Path(scratch)
        files = module.make_session(root / "files", 100 * 1024)
        large = module.make_session(root / "large", 100 * 1024)
        for n in range(2000):
            (root / "large" / f"note{n:04}.md").write_text("# Title", encoding="utf-8")
        for i in range(10):
            for binary in ([before, after] if i % 2 == 0 else [after, before]):
                for scenario in ["blank", "file", "restore-small", "restore-large"]:
                    p = root / str(i) / binary.stem / scenario
                    active, siblings = large if scenario == "restore-large" else files
                    for phase in ["fresh", "repeat"]:
                        result = module.measure(binary, scenario, active, siblings, p / phase,
                                                p / "local", observe_paint=True)
                        samples.append(dict(binary=binary.name, scenario=scenario, pair=i, phase=phase, **result))
                        output.write_text(json.dumps(samples), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("label")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--startup", action="store_true")
    mode.add_argument("--reuse", metavar="PREVIOUS_LABEL", help="Replay a previously measured build")
    args = parser.parse_args()
    src = (OUT / args.label).resolve()
    if args.startup:
        startup(OUT / "base.exe", src.with_suffix(".exe"), OUT / "startup.json")
    else:
        run(src, args.reuse)
