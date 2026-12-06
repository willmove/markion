## Why

In Visual Edit with typewriter mode enabled, pressing or dragging the mouse to select text recenters the viewport on the selection endpoint. The selected line can move away from the pointer during an otherwise horizontal drag, as reproduced for [issue #152](https://github.com/willmove/markion/issues/152).

## What Changes

- Preserve the Visual Edit viewport while the user selects already-visible text with the mouse, starting at the initial press and continuing through release.
- Center the caret using the existing typewriter behavior when the user types, including when typing replaces a mouse selection.
- Preserve source-editor pointer behavior and Visual Edit keyboard navigation outside the drag gesture.

Scope excludes new preferences and changes to virtual-list geometry.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `chrome-platform` defines the Visual Edit pointer-selection exception to typewriter centering and the return to centering on input.

## Impact

The change affects root-application caret navigation and rendered GPUI regression coverage. Selection stays in per-tab interaction state and preserves document text, version, undo history, and shared Markdown caches.
