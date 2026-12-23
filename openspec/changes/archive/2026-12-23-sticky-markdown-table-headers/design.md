## Context

Each table is part of a virtualized document item. Both grid builders already produce the header as the first row with the same column weights as the body. The item can also contain margins, controls, or quoted content.

## Goals / Non-goals

Use the current pane and table geometry on every frame. Keep the existing list measurements, cell identities, and source mapping. Avoid storing scroll positions or header copies on the document.

## Decisions

- Share one GPUI element between the two grids. Lay out the rows in source order. During prepaint, offset the original header by the distance to the visible top, clamped to the available travel inside the grid. This accounts for wrapping, resizing, and quotes. A separate floating copy would duplicate cell IDs, text layouts, and input handlers.
- Clip the body below the displayed header for both hit testing and paint. This avoids click-through and keeps theme colors and selections readable. If the header exceeds half the pane height, let it scroll normally so the user can see the body.
- Keep the current list offset across remeasurement of an edited visible table. A list splice otherwise resets the scroll position within the table. A fully visible pinned caret needs no extra scroll margin. When moving to a covered body cell, include the header height in the caret reveal request.
- Derive placement from the current layout and clip on each prepaint, including list retries. No Markdown derivation or history update is needed.

## Risks / Trade-offs

- An unusually tall header could obscure the body. Allow it to scroll away when the pane cannot accommodate both.
- Moving text can affect pointer and keyboard navigation. Exercise scrolling, selection, and editing through the GPUI test window in addition to checking the geometry.
