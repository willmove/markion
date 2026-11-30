## Why

Ubuntu shows a generic icon for the running Markion window because its desktop launcher and window report different IDs. In rendered documents, Chinese text in HTML emphasis can display as missing-glyph boxes when the primary italic font lacks Chinese glyphs.

## What Changes

- Match the Linux window ID and X11 window class to the existing `markion.desktop` launcher so Ubuntu can associate the running window with the packaged icon.
- Allow Linux shaping to fall back to upright Chinese fonts for italic or oblique text and synthesize the requested slant on those glyphs.
- Verify the launcher metadata in Linux packages and exercise mixed Latin and Chinese text through the Linux shaping and rasterization path.

Non-goals include changes to application artwork, AppImage installation behavior, and Markdown or HTML parsing rules.

## Capabilities

### New Capabilities

### Modified Capabilities

- `release-packaging` aligns the Linux launcher filename, startup window class, and Wayland application ID.
- `document-typography` specifies legible styled glyphs when fallback crosses font styles on Linux.

## Impact

The changes affect Linux window bootstrap, cargo-packager's shared desktop entry, package verification, and the vendored GPUI Linux text backend. Document source, versioning, and per-version Markdown caches are unaffected.
