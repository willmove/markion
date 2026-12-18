## Context

AppKit queries the UTF-16 marked range synchronously. GPUI converts a missing first rectangle to a zero rectangle. At EOF the previous line layout has the insertion point but cannot resolve newly inserted bytes until paint.

## Goals / Non-Goals

Provide a stable first rectangle throughout preedit. Keep the existing text, selection, undo and viewport behavior.

## Decisions

Resolve the active composition against the painted anchor. Reuse the existing caret geometry helper and line cache. Do not reshape during a query or guess a screen coordinate. Other range queries continue to use their own endpoints.

## Risks / Trade-offs

Constrain the special case to the active mark so unrelated ranges still report their own widths. Cover Unicode boundaries and check real candidate coordinates in addition to GPUI geometry.
