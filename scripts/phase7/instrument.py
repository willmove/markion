"""Extra phase-seven markers on an already instrumented phase-five archive."""

import sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
if (root / ".git").exists() or not (root / "phase5-apple").is_dir():
    raise ValueError("Expected a temporary instrumented archive")


def insert(file, anchor, event, before=False, value="0"):
    file = root / "src/app" / file
    text = file.read_text()
    if text.count(anchor) != 1:
        raise ValueError(anchor)
    hook = f'\nperformance::sample("{event}",{value});\n'
    file.write_text(text.replace(anchor, hook + anchor if before else anchor + hook))


insert("documents.rs", "let save_result = self\n            .active_tab_mut()", "save_begin", True)
insert(
    "documents.rs",
    "if save_result\n            .as_ref()\n            .is_err_and",
    "save_return",
    True,
)
insert(
    "documents.rs",
    "self.active_tab_mut().record_save_conflict();\n            self.prompt_external_save_conflict(window, cx);",
    "conflict",
    True,
)
insert(
    "documents.rs", "self.trf(Msg::StatusSaved, &[&display_path])\n            }", "save_end", True
)
insert(
    "root_view.rs", "let blocks = self.active_tab().document.visual_blocks_shared();", "projected"
)
insert("root_view.rs", "self.active_tab_mut().sync_visual_list(&blocks);", "spliced")
insert(
    "root_view.rs",
    "self.finish_diagram_viewport_after_draw(cx);",
    "scroll",
    True,
    "if self.active_tab().is_image() {0} else {self.active_tab().visual_list.logical_scroll_top().item_ix as u64}",
)

atomic = root / "src/storage/atomic.rs"
source = atomic.read_text()
# Record complete durable publication including permissions and directory sync.
# Emit after the operation so tracing I/O is outside each measured interval.
source = (
    source.replace(
        "file.write_all(bytes)?;",
        """
        let write_start = std::time::Instant::now();
        file.write_all(bytes)?;
        let written = write_start.elapsed();""",
    )
    .replace(
        "commit_file(&temp, path, replace_existing)?;",
        """let flushed = write_start.elapsed();
        commit_file(&temp, path, replace_existing)?;
        let replaced = write_start.elapsed();""",
    )
    .replace(
        "sync_parent(parent);",
        """
        sync_parent(parent);
        let synced = write_start.elapsed();
        if path.extension().is_some_and(|x| x=="md")
            && let Some(log)=std::env::var_os("MARKION_SAMPLE_LOG")
            && let Ok(mut out)=OpenOptions::new().append(true).open(log) {
            for (stage, elapsed) in [("write_us",written),("flush_us",flushed-written),
                ("replace_us",replaced-flushed),("directory_us",synced-replaced)] {
                let t=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_micros();
                let _=writeln!(out,"{t},{stage},{}",elapsed.as_micros());
            }
        }""",
    )
)
for marker in ("let write_start", "let flushed", "let synced"):
    if source.count(marker) != 1:
        raise ValueError(marker)
atomic.write_text(source)
