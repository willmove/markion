## Context

A displayed text boundary can correspond to two byte positions separated by hidden markup. Pointer-down uses caret affinity. Drag movement previously picked the downstream position even for the right edge of a selection. Reversing direction can leave the same erroneous offset at the fixed anchor.

## Goals / Non-Goals

Correct the canonical selection before copy or editing. Keep caret placement, explicit source edits, atomic hit testing and structured cell selection independent. No parser, clipboard, persistence or command changes.

## Decisions

Resolve the displayed hit through its local projection, then use the cached inline runs of the entire block to find the first and last selected content bytes. Inline code, scripts and other objects can split a paragraph into separate painted fragments. A single fragment cannot determine which delimiters lie between it and its neighbor. Prefer the content side when the drag stays within a wrapper. Keep complete wrappers paired when the drag also covers adjacent prose. Use the existing exact inline ranges to distinguish these cases, without parsing Markdown during mouse movement. Preserve direction in the existing selection state. A collapsed click keeps its original affinity. The document version and cached Markdown state do not change until an edit is applied.

## Risks / Trade-offs

A drag may reverse direction or return to the same displayed boundary. Test both directions, partial selections, mixed runs, nested formatting and the segment ends. Verify ordinary aligned tables and formatted cells separately. Keep existing source and atomic behavior where there is no exact hidden boundary.
