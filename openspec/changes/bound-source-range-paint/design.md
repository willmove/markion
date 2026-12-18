## Context

A full selection over many short lines has quadratic prefix accumulation. The scroll container publishes its clip during both prepaint and paint.

## Goals / Non-Goals

Remove repeated traversal while preserving line-ending selections, glyph shaping, wrapped rows and search result indices. Full document shaping is outside this change.

## Decisions

Build the already required prefix positions while preparing wrapped line heights. Locate the clipped logical line range with binary search. Reuse that range for selection and match quads and publish the full positions with the existing source layout. Offscreen matches still participate in navigation. No cross-frame geometry cache or Markdown parse is added.

## Risks / Trade-offs

Retain partially visible wrapped rows and exact clip boundaries. Test empty geometry, wrapped rows, an offset clip and a large selection. Check the active search hit remains visible in the candidate.
