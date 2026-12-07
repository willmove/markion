# Tasks: add-writing-diagram-and-import-formats

## 1. Writing, academic, tabular/log, and diagram classification + highlighting

- [x] 1.1 Update `src/storage/file_tree.rs` (and re-exports in `src/storage/mod.rs`, `src/lib.rs`): add `mdx`/`qmd` to `MARKDOWN_EXTENSIONS`, add `tex`/`latex`/`bib`/`typ`/`dot`/`gv` to `DATA_EXTENSIONS`, add `DIAGRAM_EXTENSIONS` (`mmd`/`mermaid`) + `is_diagram_path` + `FileTreeFileKind::Diagram` + `DocumentKind::Diagram`, and route structured plain-text extensions (`log`/`csv`/`tsv`/`org`/`rst`/`adoc`/`asciidoc`) to `DocumentKind::Data`. Update `SaveTarget::for_document_path` in `src/app/save_dialog.rs` so `.mdx`/`.qmd`/`.mmd` preserve their extension on Save As.
- [x] 1.2 Extend `src/highlight.rs` so `.csv`/`.tsv`/`.org`/`.rst`/`.adoc`/`.asciidoc`/`.tex`/`.latex`/`.bib`/`.typ`/`.dot`/`.gv` resolve cleanly through `two-face`, and add lightweight Mermaid syntax highlighting (`%%` comments, diagram directives/keywords, strings, numbers) for `.mmd`/`.mermaid`. Update `src/ui/icon.rs` icons for new extensions.

## 2. Standalone Mermaid live preview

- [x] 2.1 Add per-version cached `diagram_preview_blocks()` to `DocumentTabState` (`src/app/state.rs`).
- [x] 2.2 Wire `DocumentKind::Diagram` into `effective_view_mode` (`src/app/preview.rs`), `set_view_mode` (`src/app/workspace.rs`), and preview/outline rendering (`src/app/root_view.rs`), so `.mmd`/`.mermaid` tabs support Edit / Split Preview / Read with live rendered Mermaid SVG + click-to-zoom/pan and clamp Visual Edit to Split Preview.

## 3. Lightweight `.html` / `.odt` / `.epub` importer (`crates/doc-import`)

- [x] 3.1 Create GPUI-free crate `crates/doc-import` (`markion-doc-import`) using only existing workspace dependencies (`markion-html-import`, `zip`, `roxmltree`, `percent-encoding`, `thiserror`), implementing bounded HTML, ODT, and EPUB-to-Markdown conversion with comprehensive unit tests. Register it in root `Cargo.toml` with `[profile.dev.package.markion-doc-import] opt-level = 2`.
- [x] 3.2 Add `src/app/doc_import.rs` and wire `ImportDocument` action into native menus (`src/app/bootstrap.rs`), in-window File menu (`src/app/root_view.rs`), and `.odt`/`.epub` external drag-and-drop (`src/app/workspace.rs`), opening imported Markdown as an untitled draft tab. Add localized i18n strings across all 8 languages (`src/i18n.rs`, `src/i18n/ko.rs`).

## 4. Verification, real-machine testing, and storage-size comparison

- [x] 4.1 Run `LC_ALL=C cargo test --workspace` and verify all crates and new unit/GPUI tests pass.
- [x] 4.2 Build release binary (`cargo build --release`), record Phase 2 binary & compressed installer sizes vs Baseline and Phase 1, and perform real-machine X11 GUI testing on `.mmd` live Mermaid preview, `.tex`/`.typ`/`.csv`/`.rst` highlighting, and real `.html`/`.odt`/`.epub` imports.
- [x] 4.3 Run `openspec validate add-writing-diagram-and-import-formats` and commit Phase 2.
