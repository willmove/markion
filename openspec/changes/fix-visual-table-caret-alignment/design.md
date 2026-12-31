## Context

GPUI paints each wrapped row with its own horizontal alignment. TextLayout position queries use the unshifted left edge and ordinary pointer hits return the containing glyph's start. A separate padding handler always chooses the cell start.

## Goals / Non-Goals

Keep source selections and the visible caret at the same character boundary in left, centered and right-aligned text cells. Keep existing object editors, projection and table command semantics.

## Decisions

Use the shaped layout's actual wrap boundaries and advance widths in the app. Share per-row coordinates between pointer hits, navigation, selection, marked ranges and caret placement. Use nearest insertion edges for ordinary cell clicks and drags, retain character hits for word selection and links. Respect side padding and keep structural controls in charge of their own hits.

Data flows from the existing cell projection through the measured GPUI text to display coordinates and back through the same source mapping. A single translation of the entire element would fail on unequal wrapped rows. Retain the ordinary GPUI path outside table fields. No additional parsing, shaping or document-version cache invalidation is required.

## Risks / Trade-offs

Wrap boundaries have two possible caret positions. Preserve the editor's existing boundary affinity and test the interiors of short continuation lines. Test empty cells, text selection, keyboard placement and undo independently. Preserve the original failure records for comparison.
