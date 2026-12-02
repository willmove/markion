## Context

The former empty-state branch used generic pane padding. The current document projection includes an insertion row even when the source is empty.

## Goals / Non-Goals

Reuse the document column and paragraph metrics for the empty prompt. The prompt and examples link remain outside the Markdown projection.

## Decisions

Paint the prompt on the existing insertion row with one paragraph line of height. That row already shares the render column, pane padding, and typewriter offset with the first typed paragraph. Preserve its existing input and caret path.

## Risks / Trade-offs

Use a layout regression check to compare the prompt and first paragraph in constrained and adaptive widths.
