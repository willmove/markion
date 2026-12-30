## Why

The built-in Word exporter turns Mermaid into pixels. A reader who needs to revise a process step, class member or relationship must currently recreate the diagram. The exporter should preserve editable content while keeping Markion downloads small.

## What Changes

- Export flowcharts, sequence, class, state and ER diagrams to a native Word drawing canvas with editable shapes, text and lines.
- Provide a sanitized SVG with a PNG backup for other readers and for diagrams outside the native mapping. Preserve the existing source fallback and image policy.
- Target 60,000,000 bytes per downloadable package with lossless packaging changes and report actual sizes.

Non-goals include rewriting Markdown after Word edits, changing successful Pandoc conversions, removing features or adding runtime decompression to reduce the executable size.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `export` — editable built-in DOCX diagrams with compatible representations.
- `release-packaging` — track download size and preserve the complete installed payload.

## Impact

Reuse the headless Mermaid backend and current Word writer. Keep layout work on the export path using cached document blocks. Preserve preview caches, editor performance, offline assets and platform renderers. Packaging tools run only during distribution builds.
