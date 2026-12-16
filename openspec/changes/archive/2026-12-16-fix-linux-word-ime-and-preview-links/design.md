## Context

The DOCX writer already orders definitions by first use. Preview elements install listeners while painting. XIM focus can be acquired before a layout exists, and a popup-only IME may never supply inline preedit.

## Goals / Non-Goals

**Goals** — one visible number per note, a fresh composition anchor, and correct single-click dispatch regardless of repaint timing.

**Non-Goals** — changing platform settings, forcing repaints, or moving derived state out of existing document caches.

## Decisions

- Use the referenced prefix of the note table to distinguish a first mark from a repeat. Bookmark the mark and emit a superscript cross-reference with a cached number. A second native mark makes readers allocate another note even with the same XML ID.
- Resolve the active input handler's current caret at key dispatch, using window-relative device coordinates. Focus-only updates miss clicks and layout changes. Avoid parsing Markdown or rewriting selection during positioning.
- Register both mouse edges in one paint. Check live selection identity on release, hit-test the release run, and clear an outside release without opening a link. No delay or synthetic extra click is required.

## Risks / Trade-offs

- Office field support varies. Check visible numbers and note bodies as well as the XML with both cover settings.
- Input methods own final popup placement. Record actual window geometry and distinguish platform coverage from tests.
- Exercise immediate release, drag and missing targets alongside existing selection tests. Reject unrelated buttons and stale releases.
