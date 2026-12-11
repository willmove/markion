## Context

The pane widths in the session and the visibility settings are user preferences. Both chrome styles render the panes and their dividers in the same workspace row. The viewport helper already accounts for window decoration insets and interface zoom.

## Goals / Non-Goals

Keep a usable document column during live resizing and make the existing sidebar commands usable at compact widths. Native resizing and the stored editor/preview ratio are outside this change's scope.

## Decisions

- Derive docked pane widths from the workspace's logical width after reserving space for a docked AI panel. Reserve 520 logical pixels for the document, plus one pixel for each visible divider. Fit both panes whenever both minimum widths fit. Give the left sidebar priority when allocating space above the minima so Files stays useful for navigation. Collapse the right Outline first, then the left pane when its minimum cannot fit.
- Recalculate on render from preferred widths and visibility. Existing window bound persistence still captures window geometry. Document and sidebar content reuse the same per-version caches, scroll handles, and bounded file tree rendering.
- Let an explicit request reveal a collapsed pane over the workspace at the corresponding edge. Store at most one overlay in the current window. Escape closes the overlay and a wide-enough layout docks it again. A floating pane uses the same contents and can fit within the workspace even on a narrow display or in a tiled window.

## Risks / Trade-offs

- A shrinking right pane can release enough room for the left pane to recover some width at the moment the right pane collapses. The document gets at least its reserved width through that transition.
- A pending file name needs a visible input when Files is collapsed. Use the document column's existing fallback. Release file-search input focus when its panel closes.

## Migration Plan

Use the current session and preference fields with their existing defaults.
