# Proposal

## Why

The preview scanner loses the end of a skipped script or style element. Body text, formatting, images and even tables can appear in rendered documents and derived exports.

## What Changes

- Suppress script and style bodies in shared HTML previews, including table discovery and cell handling.
- Recognize exact closing names, handle malformed endings and retain the authored source.

Non-goals include running scripts, interpreting CSS, changing raw HTML export or redesigning Markdown inline editing.

## Capabilities

### Modified Capabilities
- `markdown-editing` — keep raw-text bodies out of shared HTML preview parts and image descriptors.
- `html-table-rendering` — ignore synthetic grids and hidden cell content in raw-text elements.

## Impact

Shared parser, Visual Edit, preview and derived exports. Keep versioned block caches and source ranges intact.
