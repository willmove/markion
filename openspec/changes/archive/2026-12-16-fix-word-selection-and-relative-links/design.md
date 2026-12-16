## Context

The selection tests dispatch a press and release. A held-button movement between those events can re-enter ordinary selection extension at the point inside the selected word. Link activation handles fragments and bundled drafts, then delegates other strings directly to the OS.

## Goals / Non-Goals

Keep pointer state local to the active text gesture. Resolve saved Markdown targets once and reuse normal editor opening behavior. Keep the existing click classifier, clipboard, document format, gallery and external URL handlers.

## Decisions

- Record the press position for an unmodified multi-click. Ignore movement within GPUI's normal drag tolerance while the selection is pending. Once a drag starts, continue even if the pointer comes back. Disabling movement for the entire gesture would break intentional selection extension. The flow is press → existing range selection → optional drag → release. It does not mutate document versions, undo, or derived caches.
- Handle document fragments and gallery drafts first. Resolve authored relative Markdown paths from the saved document using the local reference decoder. Route them through Markion's tab loader and apply any heading after successful opening. A missing local target must stop here. Delegating a bare filename to the system can pick a different document.
- Keep absolute paths, external URLs and other link types outside the new relative Markdown route. Check decoded path components before joining so a drive prefix or root cannot change the base.

## Risks / Trade-offs

- Misclassifying ordinary selections → cover Shift, release, drag and re-entry.
- Lost edits or wrong-document navigation → test a dirty tab, reuse, nested and escaped paths, a fragment and a missing target.
- Synthetic events differ from desktop input → retest the packaged executable with the original Windows fixtures.
