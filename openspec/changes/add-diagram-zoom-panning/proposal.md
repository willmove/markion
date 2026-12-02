## Why

A Mermaid diagram can extend beyond the enlargement dialog even when the dialog fills most of the window. Dragging the diagram should reveal the clipped portions on a mouse with a single scroll wheel.

## What Changes

- Let users hold the left mouse button in the enlarged diagram viewport and pan horizontally, vertically, or diagonally.
- Limit panning to the diagram edges and use distinct cursors to indicate when the viewport can be grabbed and when a drag is active.
- Scope the change to the existing enlargement dialog and its intrinsic-size presentation.

## Capabilities

### New Capabilities

### Modified Capabilities

- `diagram-rendering` adds drag-to-pan to the shared enlargement dialog.

## Impact

The GPUI dialog uses the cached diagram raster and stores the scroll offset and pointer gesture as dialog state. Panning preserves the document and its per-version derived data.
