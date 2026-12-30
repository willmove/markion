## Context

The PDF and snapshot exporters share a conversion from cached preview blocks. The PDF writer can place vector SVGs, but its default SVG parser has an empty font database and its image layout only limits width. Mermaid emits text nodes and can produce very tall drawings.

## Goals / Non-Goals

Keep the PDF writer independent of Markdown and GPUI. Avoid re-parsing the document, waiting for the preview cache or introducing an external rendering tool. Snapshot exports keep the existing code path.

## Decisions

- Route PDF fences from the recursive preview walk through the same light-theme registry lookup used by Word export. Use the parsed body and pass the sanitized SVG to the PDF writer. Fall through to existing highlighted code on errors. A separate scan of Markdown could misinterpret quoted or literal fences.
- Reuse native SVG placement and the PDF font catalog, including bundled fallback fonts. This preserves sharp geometry at high zoom and avoids allocating a large PNG. Reuse the catalog across drawings without rescanning the system.
- Apply proportional fitting during pagination, where the current column width, margins and vertical space are known. Move a drawing to a fresh page if needed before shrinking it to fit that page.

## Risks / Trade-offs

- Missing fonts can silently drop SVG labels. Exercise Chinese and Latin text with bundled fonts and inspect rendered PDF pages.
- An oversized drawing may have small labels when printed. Keeping the diagram together preserves its connections, and vector output allows zooming.
- Changes to shared conversion logic could affect snapshots or source-only examples. Cover both with regression tests.
