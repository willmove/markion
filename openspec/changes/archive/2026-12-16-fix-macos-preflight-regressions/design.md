## Context

The signed Mac candidate predates the shared Visual Edit fence repair. Its other failures span clipboard parsing, pointer mapping, native commands, Find and browser formatting.

## Goals / Non-Goals

Replay the original cases on isolated documents and keep candidate identity explicit. Leave release operations and unrelated platform findings alone.

## Decisions

- Let standard font weight override tag emphasis. Treat Word's directional weight as a hint.
- Map pointer results to the authored line boundary. Preserve the two bytes in storage and avoid normalizing the whole file.
- Give AppKit the editing commands for its own fields. Keep GPUI editing available when its window has focus.
- Tie search feedback to the active result without overwriting independent file status. Retain search generation checks.
- Share the existing per-render Marked extensions across article outputs. Keep native Word references separate from visible preview numbering and sanitize browser content. Refresh bundle digests.

No change to per-version text, Markdown derivation or highlighting. The editor maps an already computed hit in constant time.

## Risks / Trade-offs

Test explicit normal CSS, one-step undo, plain LF, panel cancellation and focused paste, delayed search, repeated notes and literal code. A local executable can validate behavior only for its own build.
