## Context

The writer ends a section by inserting its properties into the last paragraph of the body buffer. Editable canvases also contain paragraphs. In the reported document the final text box receives the landscape break, and Word lays out a 726-point drawing in a 451-point portrait text column.

## Goals / Non-Goals

Keep the contents in portrait, fit the complete drawing to the usable page and resume portrait text. Preserve editable shapes, existing presets and picture fallbacks. No new preferences or rendering dependencies.

## Decisions

- Match the outer paragraph ending the buffer, accounting for nested paragraphs in the writer's own markup. This also works after moving a preceding heading and when building front matter separately. Preserve the existing small paragraph after a table.
- Use the existing proportional drawing extent and margins for both the editable canvas and its fallback. Verify against effective Word page geometry with automatic rotation enabled and disabled.
- Work only on the generated Word XML from shared preview blocks. No changes to versioned caches.

## Risks / Trade-offs

A raw count of section tags can pass even when a section is nested inside a drawing. Check direct ancestry and inspect Word-rendered pages, including the farthest node and the following text.
