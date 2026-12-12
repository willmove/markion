## Why

After the GPUI 0.3 upgrade, Windows paints opaque white behind Compact chrome even when the system backdrop succeeds. Mixed clipboard formats can trigger image import for a copied table, and the new Wayland and accessibility APIs need additional integration.

## What Changes

- Couple Desktop Acrylic and renderer transparency on Windows, including a solid fallback and immediate reset.
- Follow advertised Wayland blur capability and match the blur region to client corners.
- Expose named focus targets for the document and Preferences.
- Prefer text for plain paste and structured data for copied tables with bitmap previews. Preserve image copying and paste into fields.
- Verify output on native Windows and Linux graphics backends.

Non-goals include changing the theme, changing GPUI versions, and exposing a full accessible text editor.

## Capabilities

### New Capabilities

### Modified Capabilities

- `chrome-platform` covers native composition, Wayland geometry and focus semantics.
- `markdown-editing` specifies mixed clipboard format selection.

## Impact

The changes affect the app's chrome and clipboard handling, the vendored GPUI platform adapters, and tests. Document version caches, undo boundaries and workspace crate boundaries remain intact.
