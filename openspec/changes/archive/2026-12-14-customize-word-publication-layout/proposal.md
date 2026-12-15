## Why

Exporting a long report currently loses display equation placement, alert semantics and page structure. Tables have equal widths and large diagrams shrink to an unreadable size. Authors need reusable, adjustable Word layouts including their own cover artwork.

## What Changes

- Add Standard, Report and Compact presets and persistent typography, cover, navigation, diagram and table settings to built-in export preferences.
- Give the browser workspace a local Word layout panel and one themed OOXML writer for articles with or without math.
- Support local image and DOCX cover backgrounds with editable document-specific text. Preserve authored text, Office Math, numbering, column proportions and content order.
- Add table pagination, themed alerts, document styles, navigable contents, page fields, captions and optional landscape diagram sections.

Non-goals include executing or cloning arbitrary template content, changing Pandoc templates, uploading article data, or changing editing semantics.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `export` covers built-in layout, pagination and rendering.
- `theme-preferences` covers persisted desktop Word controls.
- `wechat-workspace-content-export` covers browser Word controls and article fidelity.

## Impact

Only export snapshots and preferences change. Keep cached preview and source mapping per version, keep GPUI in the root package and preserve the workspace's offline security boundary.
