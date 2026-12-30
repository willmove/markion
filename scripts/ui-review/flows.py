"""Run scripted tasks against two exported revisions. Does not edit either checkout."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "target/review"
DOCS = ROOT / "docs/verification/desktop-ui"

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--images", action="store_true")
parser.add_argument("--final", action="store_true", help="Recheck only the final application export")
args = parser.parse_args()
test = "desktop_image_replay" if args.images else "desktop_task_replay"
source = "image-results.json" if args.images else "flow-results.json"
suffix = "-images.json" if args.images else "-flows.json"
for name in (["final"] if args.final else ["base", "latest" if args.images else "candidate"]):
    src = (OUT / name).resolve()
    if src.parent != OUT or (src / ".git").exists():
        raise RuntimeError("Use a throwaway archive under target/review")
    shutil.copyfile(DOCS / "sample.md", src / "review-sample.md")
    template = Path(__file__).with_name("flows.rs").read_text(encoding="utf-8")
    for key, mode in [("ENTER_READ", "Read"), ("RETURN_EDIT", "VisualEdit")]:
        gesture = f"a.set_view_mode(ViewMode::{mode},cx);" if name == "base" else "a.toggle_direct_read(cx);"
        template = template.replace("/* " + key + " */", gesture)
    app = src / "src/app"
    (app / "review_flow_tests.rs").write_text(template, encoding="utf-8")
    module = app / "mod.rs"
    if "mod review_flow_tests;" not in module.read_text(encoding="utf-8"):
        with module.open("a", encoding="utf-8") as f:
            f.write("\n#[cfg(test)]\nmod review_flow_tests;\n")
    # Reuse the already built local Windows platform packages. The experiment
    # must never replace a different vendored implementation.
    subprocess.run(["git", "diff", "--exit-code", "c2900bb6", "--", "vendor/gpui/crates",
                    "vendor/cc-rs", "vendor/pulldown-cmark"], check=True, cwd=ROOT)
    manifest = src / "Cargo.toml"
    manifest.write_text(manifest.read_text(encoding="utf-8").replace(
        'path = "vendor/', f'path = "{ROOT.as_posix()}/vendor/'), encoding="utf-8")
    env = dict(os.environ, CARGO_BUILD_JOBS="3", CARGO_TARGET_DIR=str(ROOT / "target"))
    subprocess.run(["cargo", "test", "--locked", "--offline", "--config",
                    "profile.test.package.markion.opt-level=0", "--config",
                    "profile.test.package.markion.debug=0", "--bin", "markion",
                    test], env=env, cwd=src, check=True)
    data = json.loads((src / source).read_bytes())
    if args.images:
        assert len(data) == 40 and all(row["claims"] == int(row["open"]) for row in data)
    else:
        assert len(data) == 50 and all(row["correct"] for row in data)
    shutil.copyfile(src / source, DOCS / (name + suffix))
