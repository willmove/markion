## Context

The source pane already publishes wrapped geometry for typewriter centering. In ordinary editing there is no vertical correction after the active caret changes.

## Goals / Non-Goals

Show the insertion row after navigation and typing. Keep wheel, tab restoration and pointer selection independent. Leave visual editing and typewriter behavior intact.

## Decisions

Request a single reveal on the document tab. Consume it after the current wrapped source layout is available, use the minimum vertical correction and notify the existing split synchronization path only when moving the pane. Keying solely on frame changes would fight manual scrolling. Logical line counts underestimate wrapped rows. No additional document parse or persistent state is needed.

## Risks / Trade-offs

An extra frame can be needed when scrolling. Cover large jumps, both edges, wrapping, ordinary edits after manual scroll and staying still when already visible. Inspect the candidate after the frame settles as well as comparing complete saved files.
