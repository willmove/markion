## Context

The existing toolbar resolves its position through a caret-or-block fallback in the root view. The exact selection target already drives safe formatting in Visual Edit. The open context-menu change established explicit context-menu invocation as the default editing path. This preference adds an opt-in automatic path alongside it.

## Goals / Non-Goals

Use the current viewport and selected glyph layout for the toolbar. Keep canonical selection, formatting, and shared Markdown derivations on their existing paths.

## Decisions

- Store a global boolean using the existing preferences loading, saving, reset, and localized General Preferences controls. Settings files without the field adopt the off default.
- Resolve the eligible block and format target using the existing command validation. During prepaint of that row, reuse the shaped selection highlight geometry, clipped to the editor viewport. Position the measured toolbar beside the visible selected lines and defer its drawing above the document. Recompute its position from current layout after wrapping or scrolling.
- Scope the temporary geometry to each prepaint of the eligible row. The geometry never enters canonical document state, undo, or per-version Markdown caches. Retries of list prepaint use fresh geometry, and formatting dispatch revalidates its captured target.

## Risks / Trade-offs

- Long wrapped selections and styled fragments can occupy different screen positions. Use the visible first and last selected lines to choose an adjacent placement.
- Layout and clipping can leave no visible highlighted text. Suppress the toolbar until the selection is visible again.
