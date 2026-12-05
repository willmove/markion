## Why

The Read (preview) and Visual Edit panes draw an overlay scrollbar over a virtualized gpui `list`. The scrollbar took its range from `ListState::max_offset_for_scrollbar` and `scroll_px_offset_for_scrollbar`. These values count only rows that the list has measured, and those rows are near the viewport. On a long document the thumb was far too large. Dragging the thumb to the bottom of the track did not reach the last block.

## What Changes

- Add estimated scrollbar geometry to the vendored gpui `ListState`: `estimated_max_offset_for_scrollbar`, `estimated_scroll_px_offset_for_scrollbar`, and `set_estimated_offset_from_scrollbar`. They count unmeasured rows at the average measured row height.
- Use the estimated geometry in `src/app/scrollbar.rs` for the list backend, so Read and Visual Edit share it.
- Keep `scrollbar_drag_started` and `scrollbar_drag_ended`, which freeze the content height during a drag.
- Anchor a drag to the bottom of the track at the last row, regardless of the estimated height of the tail.
- Add tests in `src/app/tests.rs` for the estimated range, an unmeasured tail with much taller rows, and a 400-paragraph document in both panes.
- **Non-goals:** changing the source editor or sidebar scrollbars; changing thumb chrome, width, or colors; measuring every row up front; changing Sync scroll behavior.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `chrome-platform`: The pane scrollbar requirement now states that the Read and Visual Edit thumb size, position, and drag range come from the estimated full document extent.

## Impact

- `vendor/zed/crates/gpui/src/elements/list.rs` (`ListState`) gets the new estimated methods. Existing methods stay unchanged.
- `src/app/scrollbar.rs` selects the estimated methods for the list backend.
- `src/app/tests.rs` covers the estimated range and end-of-track dragging with uniform and mixed row heights.
- Invariants preserved: the change is presentation-only. It does not touch document text, document version, per-version `Arc` Markdown caches, memoized highlighting, or cached text handles. No new dependencies, preferences, or persisted fields.
