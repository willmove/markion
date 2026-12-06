## Why

Loading a multi-diagram document on Linux causes anonymous RSS to jump by more than 120 MiB (~310 MiB total) because each diagram render copies up to 32 MiB of system font files and clones `fontdb::Database` across unbounded concurrent background worker threads, retaining multiple glibc thread arenas. In addition, `fontdb`'s default Linux generic families (`FreeSans`/`FreeSerif`/`FreeMono`) are often absent, causing `usvg` to drop `<text>` elements in SVG images and pick poor CJK fallbacks in Mermaid diagrams.

## What Changes

- Share a process-wide bounded font-data and character-map cache across diagram and preview SVG rasterizations instead of cloning `fontdb::Database` and copying font files per render.
- Bound in-flight background diagram render concurrency with a pending queue drained on completion, matching `PreviewImageCache` patterns and preventing parallel worker-thread heap spikes.
- Populate missing generic font family bindings (`sans-serif`, `serif`, `monospace`) on the shared system font database (`DIAGRAM_FONT_DB` and `EXPORT_FONT_DB`) from installed system families when `fontdb`'s defaults do not resolve.

## Capabilities

### Modified Capabilities

- `diagram-rendering`: Shared bounded font cache, bounded background diagram render concurrency, and installed generic-family resolution for SVG/diagram `<text>` labels.

## Impact

- `src/app/diagram/fonts.rs`, `src/app/diagram.rs`, `src/app/preview_image.rs`, `src/export.rs`, and `src/lib.rs` (shared fontdb helper).
- Document parsing, caching, and source-backed editing invariants remain unchanged.
