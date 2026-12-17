## Context

The Linux reproducer uses an isolated profile, a mixed 1 MiB document and normal X11 input. The existing migration test now uses an unoccupied key. Reusing the original settings shows that sanitization still removes the override. The delivery sheet uses a narrow fallback prompt. Undo applies a checked text mutation and rechecks disk state, which has no baseline for an untitled note.

## Goals / Non-Goals

Keep dispatch unambiguous, typing responsive and data safe. Preserve synchronous source updates, UTF-8 ranges, recovery and the existing save pipeline. Avoid a new global key precedence rule or background document replicas.

## Decisions

- Resolve the one known default conflict at the effective binding and label boundary. Let the default return on reset. Keep capture validation and explicit overrides authoritative.
- When a measured row lies at least a viewport beyond the visible area and there is no painted caret yet, anchor the virtual list by row index. Use GPUI scroll_by for local refinement so the top index advances instead of accumulating a document-sized offset on the first row. Preserve the full parse fallback and verify UI behavior with matched fixtures, undo and complete disk reads.
- Reuse the scrollable themed prompt for the affected desktop path. Keep review identity checks and cancellation semantics.
- Restore the prior modified bit for untitled undo states through history. For named notes keep the live disk identity comparison, including when a draft has since been saved under a name.

## Risks / Trade-offs

A default temporarily has no key while the legacy profile owns its chord. Keep the menu action and reset path available. A stale viewport or lost dirty flag can hide data, so cover jumps in both directions, compacted history and recovered text. Compare optimized binaries separately from diagnostic builds.
