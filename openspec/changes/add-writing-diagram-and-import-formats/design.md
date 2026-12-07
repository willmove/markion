# Design: add-writing-diagram-and-import-formats

## Key Decisions

1. **DocumentKind & Extension Routing (`src/storage/file_tree.rs`)**:
   - `MARKDOWN_EXTENSIONS`: add `"mdx"`, `"qmd"`.
   - `DATA_EXTENSIONS`: add `"tex"`, `"latex"`, `"bib"`, `"typ"`, `"dot"`, `"gv"`.
   - `DIAGRAM_EXTENSIONS`: `&["mmd", "mermaid"]` with `is_diagram_path(path)` → `FileTreeFileKind::Diagram` and `DocumentKind::Diagram`.
   - Structured plain-text extensions (`"log"`, `"csv"`, `"tsv"`, `"org"`, `"rst"`, `"adoc"`, `"asciidoc"`) stay in `TEXT_EXTENSIONS` (`FileTreeFileKind::Text`) so the file tree keeps listing them, while `document_kind_for_path` maps them to `DocumentKind::Data` so they bypass `pulldown-cmark` and receive whole-file syntax highlighting. `.txt` and `.text` stay `DocumentKind::Markdown`.
   - `SaveTarget::for_document_path`: returns `SaveTarget::Markdown` only for `None` or canonical `.md`/`.markdown`/`.mdown`; all other extensions (`.mdx`, `.qmd`, `.mmd`, `.tex`, configs, code) use `SaveTarget::PreserveSource`.

2. **Standalone Mermaid Diagram Preview (`src/app/state.rs`, `src/app/preview.rs`, `src/app/root_view.rs`, `src/app/workspace.rs`, `src/highlight.rs`)**:
   - `DocumentKind::Diagram`:
     - `is_markdown() == false`, `is_source_only() == false`, `is_diagram() == true`, `uses_code_font() == true`, `uses_whole_file_highlight() == true`.
   - `effective_view_mode(view_mode, DocumentKind::Diagram)`: `ViewMode::VisualEdit => ViewMode::Split`, other modes pass through (`Edit`, `Split`, `Read`).
   - `DocumentTabState::diagram_preview_blocks(&self) -> Arc<Vec<PreviewBlock>>`: memoized per `document.version()` in a `RefCell<Option<(u64, Arc<Vec<PreviewBlock>>)>>`, returning one `PreviewBlock::CodeBlock { language: Some("mermaid"), code, source_range, list_depth: 0, fenced: true }`.
   - `root_view.rs` uses `diagram_preview_blocks()` directly when `active_kind == DocumentKind::Diagram` and `matches!(view_mode, ViewMode::Split | ViewMode::Read)` — completely bypassing `pulldown-cmark` while reusing `sync_preview_list`, `preview_block_view`, `diagram_presentation`, `diagram_inline_view`, and `diagram_zoom_view`!
   - `src/highlight.rs` adds lightweight zero-dependency Mermaid token highlighting (`%%` comments, diagram keywords, strings, numbers) for `.mmd`/`.mermaid` files since `two-face` has no built-in Mermaid grammar.

3. **Zero-New-Dep Document Importer (`crates/doc-import`)**:
   - New GPUI-free crate `markion-doc-import` depending ONLY on workspace-existing `markion-html-import`, `zip`, `roxmltree`, `thiserror`, and `percent-encoding`.
   - Public API: `import_document_bytes(format, bytes, limits) -> Result<ImportedDocument, DocImportError>` and `import_document_path(path, limits) -> Result<ImportedDocument, DocImportError>`.
   - Bounded limits (`MAX_FILE_BYTES = 32 MiB`, `MAX_TOTAL_TEXT_BYTES = 32 MiB`, `MAX_CHAPTERS = 512`).
   - HTML/HTM: UTF-8 decode + BOM strip + `markion_html_import::html_to_markdown`.
   - ODT: ZIP → `content.xml` + `roxmltree` style & block/inline/list/table walker.
   - EPUB: ZIP → `META-INF/container.xml` → OPF `<manifest>` + `<spine>` → percent-decoded, traversal-safe XHTML chapter reads → `markion_html_import::html_to_markdown` joined cleanly.
   - App wiring (`src/app/doc_import.rs`): async background conversion opening a new untitled draft tab (`draft_title = "<stem>.md"`), exposed via `File → Import Document (.html / .odt / .epub)…` and drag-and-drop for `.odt`/`.epub`.
