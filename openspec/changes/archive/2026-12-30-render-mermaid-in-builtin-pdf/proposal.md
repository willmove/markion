## Why

Markion previews Mermaid diagrams, but the built-in PDF writer prints their source. Readers lose the visual relationships that the author intended to share.

## What Changes

- Render supported Mermaid fences as static vector diagrams in built-in PDFs, including when the built-in writer takes over after a Pandoc failure.
- Preserve labels, aspect ratio and document order, fitting large diagrams within the printable area.
- Keep highlighted source for failed diagrams, source-only aliases and ordinary code.

Non-goals include changing Markdown parsing, preview scheduling, snapshot exports, other formats or successful Pandoc conversions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `export` — replace the existing PDF code-only rule for supported diagrams and narrow the HTML requirement's exception for other formats.

## Impact

The application builds PDF content from the existing shared preview blocks and diagram registry. The GPUI-free PDF crate handles SVG fonts and page fitting. No new runtime, dependency, settings, editor mutations or per-keystroke work are needed.
