## Context

Caret navigation first attempts a reveal using available geometry. For a mouse hit in a long block, the preceding caret rectangle has been cleared and the fallback is the entire list item. The fresh caret is measured later in the frame. Visible tables already defer to the painted caret.

## Goals / Non-Goals

Extend the existing caret follow behavior to partially visible items whose bounds can mislead whole-item reveal. Preserve off-screen navigation and typewriter centering.

## Decisions

At render time, defer the initial reveal when the caret is unmeasured and a visible list item extends outside the viewport inset. The normal paint path then supplies current caret geometry and applies the minimum delta. Keep the existing table path for visible and remeasured tables and use existing coarse reveal for off-screen targets that still need layout.

The event updates the source selection, then render uses the virtual list's current bounds and paint follows the caret. Selection, reveal, and scroll use per-tab presentation state and retain shared version-cached Markdown blocks.

## Risks / Trade-offs

A click must remain stable even if press and release are dispatched before the next frame. Use measured list geometry so deferral does not depend on the live drag flag. Verify a long code block and a long wrapped paragraph with real GPUI pointer events.
