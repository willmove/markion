## Why

A wide editable Mermaid drawing can cause desktop Word to rotate the contents page and clip the right side of the diagram. The section break for the drawing is being written into a shape's text box.

## What Changes

- Keep section breaks on document paragraphs when shapes contain nested paragraphs.
- Ensure editable canvases and their picture alternatives fit the printable area in the selected orientation.
- Verify both cases with the reported Markdown and add automated coverage.

Non-goals include changes to the Markdown parser, diagram backend, PDF, Pandoc or preview caches.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `export` — isolate Word diagram sections and fit native drawings to their own pages.

## Impact

Only the built-in Word writer and its regression tests change. Preserve the existing image policy, layout controls, editability and shared document state.
