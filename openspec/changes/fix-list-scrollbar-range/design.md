## Context

See `proposal.md` for motivation. Read and Visual Edit use a virtualized gpui `list` backed by `ListState`. The list measures a row only when it is near the viewport. The old scrollbar API (`max_offset_for_scrollbar`, `scroll_px_offset_for_scrollbar`, `set_offset_from_scrollbar`) used only measured rows. The scroll range was therefore short, the thumb was large, and the drag end was not the document end.

## Decisions

- Add estimated variants to the vendored `ListState` instead of measuring all rows. Measuring all rows would cost layout time on every document open and edit.
- Estimated content height = measured height + (unmeasured row count x average measured row height). The average comes from the rows measured so far.
- `estimated_scroll_px_offset_for_scrollbar` maps the current top row and its offset into the estimated extent. `set_estimated_offset_from_scrollbar` maps a drag position back to a row index and offset in the same space.
- At the bottom of the track, anchor the list after its last row and let layout fill the viewport upward using actual row heights. This reaches the document end even if the unmeasured tail is much taller than the estimate.
- `src/app/scrollbar.rs` uses the estimated methods for the list backend only. The `ScrollHandle` backend (source editor, Preferences, sidebars) is unchanged.
- `scrollbar_drag_started` also records the estimated content height, and `scrollbar_drag_ended` clears it. During a drag the estimated extent is fixed, and `estimated_scroll_px_offset_for_scrollbar` scales the live offset into the frozen extent, so the thumb does not jump as rows are measured.

## Data flow and caching

No Markdown state is involved. Geometry is read from `ListState` at paint time and written back to `ListState` on drag. Document text, version, derived `Arc` caches, the highlighting memo, and text handles are not read or changed.

## Risks

- The average row height can differ from the true height of unmeasured rows. The thumb can shift slightly as rows are measured during wheel scrolling. The drag freeze removes this during a drag.
- In Read mode the last block must be fully visible after a drag to the end. A test covers this.
