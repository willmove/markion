## Context

The tab strip already lays out an empty trailing flex item with a double-click handler. Compact mode supplies a separate drag gap for client-decorated windows.

## Decisions

Arm the existing client-side move gesture from the trailing item in client-decorated Compact mode. Track motion on the window content so the pointer can cross the strip's edge. A gesture that crosses the threshold consumes its press before requesting a compositor move. A completed double-click retains the new-tab action. The dedicated drag gap remains usable under overflow and retains its maximize gesture.

## Risks / Trade-offs

Reset the pending press on release and on each new left press so movement from a tab or button cannot consume a previous gesture. The test platform records native move requests for the simulated pointer tests. Native window movement depends on the compositor.
