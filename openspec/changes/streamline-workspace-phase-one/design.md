## Context

The compact and standard layouts share a single status row. The tree is a flat depth-first sequence. Its old row limit also limited which entries a user could reach. Startup and tab switching already use versioned Markdown caches and background scans.

## Goals / Non-Goals

Keep the editor usable at constrained widths, make save claims accurate, and bound the work attributable to Files on each keystroke. Preserve source text, selection, undo, path identity, repository ownership, recovery and configured one-click sync. Do not change the file format, add an indexer or change the four editing modes.

## Decisions

- Project the active tab's path, dirty flag and external conflict into a localized label. Preserve operation feedback. Show the count in compact mode, with a reversible disclosure for source statistics, branch and caret. Keep full detail in Standard where space permits. Compute the caret only when needed.
- Reuse a filtered index until tree replacement, local mutation, folder expansion or search changes. Keep dynamic decorations outside the cache. Use fixed-height GPUI rows built for the viewport, including an inserted create row or replacement rename row and the final root drop target. Preserve horizontal scroll and the existing scrollbar handle. No Markdown version feeds this index.
- Periodically check open files. Ignore stale outcomes and notify only for visible transitions. Use window activation for prompt rechecks, a slower fallback when inactive and existing watcher events for branch updates. Keep pre-save validation and conflict generations authoritative.
- Exercise the native binary on a disposable profile with OS events and reloads, separately from pure tests. Run the locked suite where dependencies can be restored.

## Risks / Trade-offs

A hidden invalidation could leave a stale row pointing at the wrong file. Test replacements with the same length and edits to collapsed folders. A hidden tool must remain accessible by menu or shortcut. Repeated conflict notifications can overwrite unrelated feedback. Test transitions into and out of the state. Background detection can be slower while inactive, with a recheck on return.
