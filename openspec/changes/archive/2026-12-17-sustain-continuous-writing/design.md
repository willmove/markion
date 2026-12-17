## Context

A single key passes through source mutation, versioned Markdown projection, virtual rows, paint and the compositor. The previous sender slept after each event and read the file later. Those numbers cannot separate filesystem work from event scheduling. The atomic writer synchronizes twice when preserving permissions.

## Goals / Non-Goals

Improve measured repeated work, retain recoverable source and expose navigation without leaving the keyboard. Avoid changing input batching semantics, the Markdown engine or saved preferences.

## Decisions

- Measure the same archive hooks on both builds. Match event order to content lengths and submission markers. Attribute a frame containing multiple edits to that group. Missing pixels, lost focus and invalid runs stay visible. Measure application save entry, replacement and return independently of driver readback.
- Use sampling to choose redundant work. Keep immutable per-version shared document state. Invalidate derived results when inputs change. Test against fresh computation after edits, undo and navigating to the end.
- Apply preserved permissions to the already open temporary file before its final sync. Keep write lock, conflict check, atomic replace, directory synchronization and cleanup. No background save reorder or early acknowledgement.
- Reuse the scope handler inside the picker only. Local shortcuts select a scope while preserving query, focus and marked text. Existing Tab navigation and global bindings stay available outside the dialog.

## Risks / Trade-offs

Display sampling can coalesce edits. It cannot measure photons. Fixed and fresh settings and machine coverage are reported separately. Exercise errors before replacement, IME, layout limits, external modifications, hidden tabs, memory and deferred row work. No automatic system permission grants or use of personal sessions.

## Scroll follow-up

A development trace showed private resident growth during a long scroll after typing. The existing navigation tables retain each shaped line in the current document version and recheck the entire history on each row. At the start of list paint, retain the last paint's rows, caret and pending navigation targets with matching identity and version. Expire geometry and IDs together. Rebuild tables each frame as before. Test that continued scrolling without edits has a bounded working set. Recheck memory independently of application counters.

## Image paint follow-up

The scroll probe still grew by roughly 400 MiB. Replacing only the image markers with ordinary links eliminated the growth. Native samples showed inline_target_at starting a full parser during paint. Compute inline eligibility and display title from the parser-proven image span and its title while deriving the visual block. Keep the original preview metadata and reference behavior. Preserve the full exact-target checks before source changes. Compare the same wheel trace before and after.
