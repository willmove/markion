## 1. Estimated geometry in ListState

- [x] 1.1 Add `estimated_max_offset_for_scrollbar`, `estimated_scroll_px_offset_for_scrollbar`, and `set_estimated_offset_from_scrollbar` to `ListState` in `vendor/zed/crates/gpui/src/elements/list.rs`. Count unmeasured rows at the average measured row height.
- [x] 1.2 Keep the existing scrollbar methods. Extend `scrollbar_drag_started` and `scrollbar_drag_ended` so they also freeze and release the estimated content height.

## 2. Scrollbar integration

- [x] 2.1 Use the estimated methods in `src/app/scrollbar.rs` for the list backend, so Read and Visual Edit share one path.
- [x] 2.2 Leave the `ScrollHandle` backend (source editor, Preferences, sidebars) unchanged.

## 3. Tests and validation

- [x] 3.1 Add `list_estimated_scrollbar_range_covers_unmeasured_rows` in `src/app/tests.rs`.
- [x] 3.2 Add `long_document_list_scrollbars_reach_the_last_block` in `src/app/tests.rs`. It uses a 400-paragraph document in Read and Visual Edit. It checks that the thumb is less than 10% of the track, that a drag to the bottom reaches the last block, and that the last block is fully visible in Read.
- [x] 3.3 Run `cargo test --workspace` and confirm that it passes.
- [x] 3.4 Anchor a drag to the bottom of the track at the actual document end. Add a regression for an unmeasured tail with much taller rows, then rerun the workspace tests.
