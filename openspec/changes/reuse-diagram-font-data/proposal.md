## Why

The character-map cache sped up font fallback, but shaping and outlining still open selected system font files repeatedly. Bilingual diagrams can spend hundreds of milliseconds opening the same fonts after fallback has already resolved them.

## What Changes

- Load the selected file-backed fonts into a bounded, per-render cache for shaping and outlining.
- Verify cold rendering speed and pixel equality against the current renderer.

## Capabilities

### New Capabilities

### Modified Capabilities

- `diagram-rendering` shares selected font data across text in a diagram.

## Impact

This affects background SVG conversion for diagram previews. The sanitized SVG and rendered image cache continue to serve the same document version and theme contracts.
