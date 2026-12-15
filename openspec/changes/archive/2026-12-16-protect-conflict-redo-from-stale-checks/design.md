## Context

A failed save preserves the last successful disk identity. A disk check that already observed the old bytes can finish after this failure, so comparing the path and identity alone cannot distinguish the two observations.

## Goals / Non-Goals

Preserve pending redo when the user cancels a conflict and undoes all local changes. Keep ordinary clean reloads and fresh checks that detect a restored original. Leave Markdown versions, cache lifetimes and undo snapshots unchanged.

## Decisions

Capture a per-tab counter alongside the disk identity when scheduling a poll. Increment it on each save conflict, including a second conflict of the same kind. Discard a result when the counter has changed. Comparing the conflict kind alone would miss repeated conflicts. Keep disk work off the UI thread.

## Risks / Trade-offs

Discarding an old result can defer an update until the next regular poll. Only the affected tab is skipped. Exercise the ordering deterministically by holding an actual unchanged result across a failed save and then delivering a fresh check.
