## Context

Both layouts use the same scrolling row. The row inserts a gap between tabs, and the selected outline reserves additional space inside the tab bounds for the lower curves.

## Goals / Non-Goals

Join the tab bodies at their existing hit boundaries and keep the selected shape connected to the divider.

## Decisions

- Lay out tabs edge to edge. The selected outline uses the full body width and paints its lower curves beside the tab body in the neighboring rounded corner space.
- Extend the divider opening to the curve endpoints using the same distance as the painted path. The scroll viewport still clips the opening and the decoration before the pinned controls.
- Layout and paint use the existing tab bounds and active index. Document versions and derived caches are outside this path.

## Risks / Trade-offs

- A hovered neighbor paints its own rounded highlight. Keep the selected tab curves within the neighboring bottom corner space and check the resulting seam in Windows.
