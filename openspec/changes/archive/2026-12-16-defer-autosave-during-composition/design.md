## Context

Platform composition temporarily replaces the marked source range and schedules the existing delay. A candidate pause can outlast that timer.

## Goals / Non-Goals

Protect the destination and recovery snapshot from provisional input. Retain current timing and write admission for ordinary editing.

## Decisions

Check the live marked range after identity, generation and dirty checks, before acquiring a gate or copying source. Reuse the normal timer for the active composing tab. New edits supersede the timer. This covers unmark callbacks without maintaining a second text copy or intercepting every IME transition.

## Risks / Trade-offs

- Very long candidate pause → one idle callback per configured interval with no capture or redraw.
- Composition ends without a replacement → the pending timer still sees the unmarked version.
