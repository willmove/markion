## Why

Wide Mermaid diagrams can be clipped to the middle of the drawing in Visual Edit. Fitting the entire diagram into the document column restores context, and enlargement makes small labels legible.

## What Changes

- Fit a diagram to the available width in Visual Edit, Split Preview, and Read mode while preserving its intrinsic aspect ratio.
- Reveal a magnifier on hover when the inline diagram is reduced. Clicking the diagram opens its full-size image in an in-window dialog with scrolling for oversized content.

Non-goals include changes to authored Markdown, Mermaid syntax, and export layout.

## Capabilities

### Modified Capabilities

- `diagram-rendering` defines inline sizing and enlargement in rendered modes.

## Impact

Diagram presentation and application overlays change. The dialog reuses the cached raster, and Markdown-derived state stays cached per document version.
