## Context

A desktop launch can start at the system root. The current picker also passes a filename as part of a directory URL on macOS and raises the sheet to a shielding level. The save callback consumes its path even when Git refuses admission. Recovery holds the same exclusive guard as live Git operations, sometimes indefinitely.

## Goals / Non-Goals

Keep the save panel responsive, preserve the chosen destination through short contention and protect unrelated drafts. Keep existing policy, conflict decisions, autosave ordering and atomic replacement semantics.

## Decisions

- Give AppKit the directory and name separately at normal window level. Use the system panel asynchronously and retain existing filters and cancellation. A custom file browser would duplicate OS navigation and overwrite handling. Resolve the parent returned by the picker before testing Git admission. The leaf may not exist yet, and a final symlink must not redirect a replacement to its referent.
- Install an operation-specific path claim under the exclusive Git guard before releasing that guard. Protect checkpoint paths, drafts, preimages, incoming paths and staged or conflicting entries while continuing to block competing syncs. Fall back to the affected repository if assessment fails. Skip reconciliation admission when no checkpoint exists.
- On temporary contention retry through the normal write gate every 100 ms for up to five seconds using a nonblocking timer. Waiting on a condition variable on the UI thread could deadlock Git completion. Check originating tab, path and version on resumption. Use atomic creation for delayed new destinations, and require a fresh user decision for an existing Save As replacement.
- The successful path runs the existing explicit-save and recovery cleanup sequence. Waits and failures change only transient state. No Markdown parsing, version increments, undo mutations or extra work during typing are needed.

## Risks / Trade-offs

- A long update can outlast the bounded wait. Explain that the draft remains unsaved and can be saved elsewhere.
- A completed operation may have left several checkpoints. Match assessment by operation and keep unrelated records intact.
- Native verification depends on the desktop available. Record platform gaps independently of the shared Rust tests.

## Migration Plan

Existing checkpoints remain readable. No user configuration or repository migration is necessary.
