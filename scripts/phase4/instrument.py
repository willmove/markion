"""Apply identical timing probes to disposable git archives only."""

import argparse
from pathlib import Path

parser = argparse.ArgumentParser()
parser.add_argument("archive", type=Path)
args = parser.parse_args()
root = args.archive.resolve()
if (root / ".git").exists() or not (root / "Cargo.toml").is_file():
    parser.error("Use an extracted Markion git archive in an empty directory.")
app = root / "src/app"
source = {}


def replace(file, before, after):
    path = app / file
    text = source.setdefault(path, path.read_text())
    if text.count(before) != 1:
        raise ValueError((file, before))
    source[path] = text.replace(before, after)


replace(
    "performance.rs",
    "fn record(kind:",
    """pub(super) fn sample(kind:&str,value:u64){
    use std::io::Write;
    use std::sync::{Mutex, OnceLock};
    static LOG: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let Some(log) = LOG.get_or_init(|| {
        let path=std::env::var_os("MARKION_SAMPLE_LOG")?;
        Some(Mutex::new(std::fs::OpenOptions::new().append(true).create(true).open(path).ok()?))
    }) else {return;};
    if let Ok(mut file)=log.lock(){
        let time=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros();
        let _=writeln!(file,"{time},{kind},{value}");
    }
}

fn record(kind:""",
)
replace(
    "performance.rs",
    "if let Ok(mut samples) = SAMPLES.lock()",
    "sample(kind,elapsed_us); if let Ok(mut samples) = SAMPLES.lock()",
)
replace(
    "root_view.rs",
    "self.finish_diagram_viewport_after_draw(cx);",
    'performance::sample("render",self.tabs.len() as u64); self.finish_diagram_viewport_after_draw(cx);',
)
replace(
    "application.rs",
    "app.file_tree = Some(tree);",
    'performance::sample("scan",tree.entries.len() as u64); app.file_tree = Some(tree);',
)
replace(
    "editor_element.rs",
    "self.replace_input_text(TextReplacementRange::Platform(range_utf16), new_text, cx);",
    'performance::sample("accept",new_text.len() as u64); self.replace_input_text(TextReplacementRange::Platform(range_utf16), new_text, cx);',
)
replace(
    "performance.rs",
    "if let Some(start) = tab.visual_open_profile.take() {",
    """use std::sync::atomic::{AtomicUsize,Ordering};
        static PREVIOUS:AtomicUsize=AtomicUsize::new(usize::MAX);
        let bytes=tab.document.text().len();
        let previous=PREVIOUS.swap(bytes,Ordering::Relaxed);
        if previous==usize::MAX {sample("first_paint",bytes as u64);}
        if previous!=bytes {sample("changed_paint",bytes as u64);}
        if let Some(start) = tab.visual_open_profile.take() { sample("body",bytes as u64);""",
)
for path, text in source.items():
    path.write_text(text)
