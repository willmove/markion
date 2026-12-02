## Context

Visual Edit, Split Preview, and Read mode share one enlargement dialog that displays the cached diagram at intrinsic size. GPUI already computes the scrollable bounds for this viewport.

## Goals

Share GPUI's measured scroll range between wheel scrolling and pointer panning. Track a drag across the dialog boundary until the pointer is released.

## Decisions

- Give each open dialog a scroll handle and the last position of the active pointer. Each mouse move adds its delta to the current scroll offset and clamps each axis to the measured range. Using the current position allows an immediate reversal at the scroll limits and continues naturally after wheel scrolling.
- Use a viewport hitbox to start the gesture and window-level events to follow and release it. The handle and gesture state share the dialog's lifetime. The cached raster remains the image source, and the document version and derived Markdown caches stay independent of panning.
- Map GPUI's open-hand and closed-hand cursor styles to the native hand and four-way move cursors on Windows.

## Risks / Trade-offs

The pointer can leave the viewport during a drag. Handle release across the window, and clear the gesture if a subsequent move reports that the left button is up.
