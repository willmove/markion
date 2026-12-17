"""Install timing hooks only into an extracted git archive, never the Cargo registry."""

import argparse
from pathlib import Path
import shutil
import subprocess
import sys

parser = argparse.ArgumentParser()
parser.add_argument("archive", type=Path)
parser.add_argument("--apple", type=Path, help="Local gpui_platform_apple-0.3.0 registry source")
args = parser.parse_args()
root = args.archive.resolve()
if (root / ".git").exists() or not (root / "Cargo.toml").is_file():
    parser.error("Use a disposable git archive, not a checkout")
subprocess.run(
    [sys.executable, Path(__file__).resolve().parents[1] / "phase4/instrument.py", root], check=True
)


def patch(p, before, after):
    text = p.read_text()
    if text.count(before) != 1:
        raise ValueError(f"{p} does not match the expected version")
    p.write_text(text.replace(before, after))


app = root / "src/app"
patch(
    app / "performance.rs",
    "fn note_visual_input_stage(&self, stage: &'static str) {",
    "fn note_visual_input_stage(&self, stage: &'static str) { sample(stage,0);",
)
patch(
    app / "editing.rs",
    "pub(super) fn backspace(&mut self, _: &Backspace, _: &mut Window, cx: &mut Context<Self>) {",
    'pub(super) fn backspace(&mut self, _: &Backspace, _: &mut Window, cx: &mut Context<Self>) { super::performance::sample("backspace",0);',
)
patch(
    app / "preview_image.rs",
    "    completed_bytes: usize,",
    "    pub(super) completed_bytes: usize,",
)
patch(
    app / "root_view.rs",
    'performance::sample("render",',
    'performance::sample("raster_bytes",self.preview_image_cache.completed_bytes as u64); performance::sample("render",',
)
if args.apple:
    # Keep the shipped Cargo.lock, dependency sources and GPUI untouched.
    copied = root / "phase5-apple"
    shutil.copytree(args.apple.resolve(), copied)
    with (copied / "Cargo.toml").open("a") as manifest:
        manifest.write("\n[workspace]\n")
    patch(
        root / "Cargo.toml",
        "[patch.crates-io]",
        '[patch.crates-io]\ngpui_platform_apple = { path = "phase5-apple" }',
    )
    package = 'name = "gpui_platform_apple"\nversion = "0.3.0"'
    patch(
        root / "Cargo.lock",
        package
        + '\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "40c66e5c761edd470af0006b280667165bc660767e4baf1f426eed6315ee7c52"',
        package,
    )
    # Store each drawable's enqueue boundary and actual reported timestamp together.
    # Frame completions can arrive out of order. Discard non-presented drawables.
    point = "        if self.presents_with_transaction {\n            command_buffer.commit();"
    patch(
        copied / "src/metal_renderer.rs",
        point,
        r"""
        use std::io::Write;
        static LOG: std::sync::OnceLock<Option<Mutex<std::fs::File>>> = std::sync::OnceLock::new();
        if let Some(log) = LOG.get_or_init(|| {
            let path=std::path::PathBuf::from(std::env::var_os("MARKION_SAMPLE_LOG")?).with_extension("frames");
            Some(Mutex::new(std::fs::OpenOptions::new().append(true).create(true).open(path).ok()?))
        }) {
            let queued=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros();
            let _=writeln!(log.lock(),"{queued},-1");
            let presented=RcBlock::new(move |frame: ptr::NonNull<ProtocolObject<dyn MTLDrawable>>| {
                unsafe extern "C" { fn CACurrentMediaTime() -> f64; }
                // SAFETY: Metal supplies a live drawable for the duration of this block.
                let stamp=unsafe { frame.as_ref() }.presentedTime();
                if stamp<=0.0 {
                    let _=writeln!(log.lock(),"{queued},0");
                } else {
                    let elapsed=unsafe { CACurrentMediaTime() } - stamp;
                    let now=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros();
                    let _=writeln!(log.lock(),"{queued},{}",now as i128-(elapsed*1_000_000.0).round() as i128);
                }
            });
            // SAFETY: Metal copies the heap block. The only reference captured is static.
            unsafe { drawable.addPresentedHandler(RcBlock::as_ptr(&presented)); }
        }
"""
        + point,
    )
