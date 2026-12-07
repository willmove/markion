# Proposal: add-writing-diagram-and-import-formats

## Why

Phase 1 unlocked P0 configuration files and P1 programming source files with ~50 KiB binary delta. Phase 2 focuses on Markion's core identity as a writing, documentation, and publishing studio — again with **zero new external crate dependencies**:
1. Non-Markdown structured plain-text files already in `TEXT_EXTENSIONS` (`.log`, `.csv`, `.tsv`, `.org`, `.rst`, `.adoc`, `.asciidoc`) currently flow through `pulldown-cmark`, causing headings/columns/comments to misrender even though `two-face` already bundles grammars for CSV, Org Mode, reStructuredText, and AsciiDoc.
2. Common modern writing, academic, and diagram source formats (`.mdx`, `.qmd`, `.tex`, `.latex`, `.bib`, `.typ`, `.dot`, `.gv`, `.mmd`, `.mermaid`) are not yet recognized, and standalone `.mmd`/`.mermaid` files cannot yet leverage Markion's already-bundled `mermaid-rs-renderer` + `resvg` preview pipeline.
3. Markion already ships a zero-dependency HTML-to-Markdown converter (`crates/html-import`) plus `zip` and `roxmltree`, which can import `.html`/`.htm`, `.odt`, and `.epub` documents into editable Markdown drafts with near-zero binary growth.

## What Changes

- **Structured plain-text upgrade & writing/academic extensions (zero new deps)**:
  - Route `.log`, `.csv`, `.tsv`, `.org`, `.rst`, `.adoc`, and `.asciidoc` to `DocumentKind::Data` (bypassing `pulldown-cmark` and enabling bundled `two-face` CSV / Org Mode / reStructuredText / AsciiDoc whole-file highlighting) while keeping `.txt` and `.text` in `DocumentKind::Markdown`.
  - Add `.mdx` and `.qmd` to `MARKDOWN_EXTENSIONS` (full Markdown preview/outline/Visual Edit, preserving their extensions on Save As).
  - Add `.tex`, `.latex`, `.bib`, `.typ`, `.dot`, and `.gv` to `DATA_EXTENSIONS` so they appear in the writing-focused file tree by default and highlight via the bundled `LaTeX`, `BibTeX`, `Typst`, and `Graphviz (DOT)` grammars.
- **Standalone Mermaid diagram editing & live preview (`.mmd`, `.mermaid`, zero new deps)**:
  - Add `DIAGRAM_EXTENSIONS` (`mmd`, `mermaid`), `is_diagram_path`, `FileTreeFileKind::Diagram`, and `DocumentKind::Diagram`.
  - Provide source editing in the code font (with lightweight Mermaid syntax highlighting) alongside live Split Preview and Read rendering powered by Markion's existing per-version cached `DiagramCache`, `markion-diagram`, `resvg`, and click-to-zoom/pan viewer; clamp Visual Edit to Split Preview for diagram tabs.
- **Lightweight rich-document import (`.html`/`.htm`, `.odt`, `.epub`, zero new external deps)**:
  - Add a GPUI-free workspace member crate `crates/doc-import` (`markion-doc-import`) using only existing workspace dependencies (`markion-html-import`, `zip`, `roxmltree`, `thiserror`) with bounded archive/text limits and path-traversal guards.
  - Expose `File → Import Document (.html / .odt / .epub)…` in both native and in-window menus, plus external drag-and-drop import for `.odt` and `.epub`, running conversion on a background thread and opening the Markdown result as an untitled draft tab.
  - Localize all new user-facing strings across all 8 supported languages (`src/i18n.rs`, `src/i18n/ko.rs`).

## Capabilities

### New Capabilities

- `writing-diagram-and-import`: Covers structured plain-text reclassification, academic/writing source formats (`.mdx`, `.qmd`, `.tex`, `.bib`, `.typ`, `.dot`, `.gv`), standalone `.mmd`/`.mermaid` live diagram preview, and bounded `.html`/`.odt`/`.epub` import into Markdown drafts.

## Impact

- New GPUI-free crate `crates/doc-import` (`markion-doc-import`), wired into root `Cargo.toml` (`[profile.dev.package.markion-doc-import] opt-level = 2`). Zero new external crates added to `Cargo.lock`.
- `src/storage/file_tree.rs`, `src/storage/mod.rs`, `src/lib.rs`, `src/highlight.rs`, `src/ui/icon.rs`
- `src/app/state.rs`, `src/app/preview.rs`, `src/app/root_view.rs`, `src/app/workspace.rs`, `src/app/editor_element.rs`, `src/app/save_dialog.rs`, `src/app/bootstrap.rs`, `src/app/mod.rs`, `src/app/doc_import.rs`
- `src/i18n.rs`, `src/i18n/ko.rs`
- **Invariants preserved**: per-version `Arc` caching for diagram preview blocks; memoized whole-file highlighting; GPUI-free member crates; bounded ZIP/XML import limits; background-thread conversion; zero new external dependencies.

**Non-goals:** Embedded Typst or LaTeX compilers; PDF reading/rendering; full ODT/EPUB image extraction to disk; `.xlsx`/`.pptx`/`.doc` rendering; WYSIWYG CSV grid editing.
