## Why

Dragging the main window narrower can leave little space for the document because the Files and Outline panes keep their preferred widths. The workspace should make room for the document during the drag and recover the user's preferred layout when space returns.

## What Changes

- Reduce the docked pane widths as the window narrows. Collapse the detached Outline before the left sidebar when space is tight.
- Restore available pane space and visibility when the window widens, honoring saved widths and deliberate visibility choices.
- Let the existing sidebar commands reveal an automatically collapsed pane at narrow widths.

Non-goals include redesigning the chrome or changing the editor/preview split ratio, platform window controls, or preference schema.

## Capabilities

### New Capabilities

### Modified Capabilities

- `chrome-platform` gains live width-aware presentation for the workspace sidebars.

## Impact

GPUI workspace layout, sidebar actions and layout tests. The layout reuses the existing per-document caches, bounded file tree rendering, and pane preferences.
