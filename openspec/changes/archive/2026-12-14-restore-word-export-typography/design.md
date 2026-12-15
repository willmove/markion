## Context

A single native equation routes the entire MarkNice article through the OOXML writer. The HTML importer normally applies the pinned Word helpers for line breaks and compact cell styles. Its DOM splitting clones elements and would break the equation map keyed by node identity. The Rust writer already shares one table builder for pipe and HTML tables.

## Goals / Non-Goals

Keep Word layout predictable for Chinese text without changing the live preview, equation representation, editor caches, or export options.

## Decisions

- Normalize quote alignment on the detached Word snapshot and honor explicit horizontal alignment. In native output prevent justified prose from expanding at manual line breaks. Preserve the original nodes so formulas retain their position and identity.
- Use Word cell margins inside the existing table grid. Read compact MarkNice padding from the selected theme. The Rust writer sets symmetric margins and removes the body paragraph gap in cells. Paragraph indents alone would miss shading, wrapping and centered content.
- Select Microsoft YaHei in Windows document styles. Keep font selection local to DOCX generation so a preferences or UI dependency is unnecessary. Preserve code and mathematical typography and other platforms' defaults.
- Word in compatibility mode expands percentage table widths by both horizontal margins. Set the MarkNice table width to the same number of twips as its text column. Emit explicit Word breaks for preview spans marked as line breaks because Word treats literal newlines in text runs as spaces.

## Risks / Trade-offs

- Inset cells can wrap earlier. Check a multi-page report and keep the grid width and column alignment unchanged.
- Font metrics can move page breaks. Verify Word's resolved fonts and inspect page output alongside the package checks.
