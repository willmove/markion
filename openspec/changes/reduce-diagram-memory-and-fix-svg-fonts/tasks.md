## 1. Shared Font Database & Generic Family Resolution

- [x] 1.1 Add shared `system_fontdb()` and `configure_generic_font_families()` helpers that load system fonts and bind any unresolved `sans-serif`, `serif`, or `monospace` generic family to an installed face; use them in `DIAGRAM_FONT_DB` and `EXPORT_FONT_DB`.
- [x] 1.2 Refactor `src/app/diagram/fonts.rs` to provide a process-shared bounded `DiagramFontCache` (sharing cached font files, additive `Arc<fontdb::Database>`, and `CharacterMaps` across renders) and wire `preview_image::rasterize_svg_bytes` to reuse it.

## 2. Bounded Diagram Render Concurrency

- [x] 2.1 Add bounded in-flight tracking and a pending FIFO queue (`DIAGRAM_RENDER_CONCURRENCY`) to `DiagramCache` and `MarkionApp::schedule_diagram_renders`, draining queued renders on completion.

## 3. Verification

- [x] 3.1 Add unit and GPUI tests covering generic font family resolution for SVG `<text>`, shared font-cache reuse across renders, and bounded diagram render queue draining.
- [x] 3.2 Run real-machine memory verification on `markdown-full-compatibility-test.md` and confirm `/proc/<pid>/status` RSS and `smaps` arena usage drop substantially and SVG text renders visibly.
