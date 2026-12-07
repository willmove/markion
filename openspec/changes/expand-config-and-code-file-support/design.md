# Design: expand-config-and-code-file-support

## Context

Markion already bundles `two-face 0.5` (`two_face::syntax::extra_newlines()`, 961 KiB, ~150+ grammars) and `syntect 5.2`, and already has a whole-file source-only document pipeline (`DocumentKind::Data`, `data_highlight_spans`, `build_text_runs`, code font slot). This change generalizes that pipeline across P0 configuration/project-meta files and P1 web/script/programming source files with **zero new external dependencies**.

## Key Decisions

1. **Disjoint static classifiers in `src/storage/file_tree.rs`**:
   - Keep `MARKDOWN_EXTENSIONS` and `TEXT_EXTENSIONS` intact (Phase 2 handles `TEXT_EXTENSIONS` reclassification).
   - Expand `DATA_EXTENSIONS` (or keep `DATA_EXTENSIONS` + add `CONFIG_EXTENSIONS` and `CONFIG_FILENAMES` / prefix matchers like `.env.*`, `Dockerfile.*`, `Containerfile.*`, `Makefile.*`) under `is_data_path(path)` → `DocumentKind::Data` / `FileTreeFileKind::Data`.
   - Add `CODE_EXTENSIONS` + `is_code_path(path)` → `DocumentKind::Code` / `FileTreeFileKind::Code`.
   - `DocumentKind` gains `Code` and helper methods: `is_markdown()`, `is_source_only()`, `uses_code_font()`, `uses_whole_file_highlight()`.
   - `is_openable_text_path(path)` becomes `is_markdown_path || is_text_path || is_data_path || is_code_path`.
   - `is_always_excluded(path)` applies only to directories in `collect_file_tree_entries` (keeping `file_tree_watch_path_is_relevant` safe for directory components while letting regular `.env` files trigger updates when `show_hidden` is on).

2. **Two-tier visibility in `FileTree`**:
   - Add `show_code_files: bool` (default `false`) to `AppPreferences`, `config.toml` persistence, `FileTree`, and `MarkionApp`.
   - Expose a compact toggle button in the Files panel workspace header (`Icon::FileCode`, active highlight when on) plus a boolean row in Preferences → General (`Msg::PrefPanelShowCodeFiles`).
   - All direct open flows (File → Open, drag-and-drop, CLI, session restore, recent files, Git conflict view) use `is_openable_text_path` unconditionally, so code files always open even when `show_code_files` is off.

3. **Path-aware highlighting & guardrails (`src/highlight.rs`, `src/app/state.rs`)**:
   - Add `highlight_source_document(text: &str, path: &Path) -> Option<Vec<HighlightedSpan>>` (keeping `highlight_data_document` delegating to the same core).
   - Guardrails before `syntect`: skip highlighting if `text.len() > 512 * 1024` or `text.lines().any(|l| l.len() > 16 * 1024)`.
   - Resolution order: exact/prefix filename mapping → hand-mapped extension aliases → `registry().find(ext)` → `syntax_set.find_syntax_by_first_line(first_line)`.
   - Memoize in `DocumentTabState` by `(version, Option<PathBuf>)` so path changes invalidate cached spans even when buffer text/version did not change.
   - Enrich `classify_scopes` with function/tag/section/diff scopes while keeping Markion's 6 `HighlightKind` classes unchanged.

4. **Format-preserving `Save As` (`src/app/save_dialog.rs`, `src/app/documents.rs`)**:
   - Add `SaveTarget::PreserveSource` used when `active_tab.document.path().is_some_and(|p| !is_markdown_path(p))`.
   - `SaveTarget::PreserveSource` skips the `.md` filter and returns the user-chosen path unmodified.

5. **Binary protection (`src/lib.rs`)**:
   - Reject buffers containing `0x00` in `read_document_source` with `io::ErrorKind::InvalidData`.
