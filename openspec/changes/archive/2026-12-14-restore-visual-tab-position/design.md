## Context

The source selection survives tab switches. The visual list loses its scroll anchor when dormancy resets it to zero rows. The next render recreates rows with fresh block IDs.

## Goals / Non-Goals

Recover the viewport in the first rebuilt frame with constant extra storage per tab. Keep the normal lazy cache eviction and avoid additional Markdown parsing on tab switches.

## Decisions

- Track which document version the synchronized list represents. Save its logical top row and pixel offset before eviction. A row index survives regeneration of block IDs for the same text. Revealing just the caret would lose manual scrolling, and keeping measured rows would retain layout data.
- After the normal list splice and spacer creation, consume a matching saved position once. GPUI can then measure from that row and constrain the result to the viewport. Existing navigation and typewriter requests still run afterwards.
- Preserve a pending position across switches before a repaint. Clear it when replacing a document and reject stale versions.

## Risks / Trade-offs

- A change in row height while a tab is inactive can alter the visible text within a row. Let the current layout constrain the restored offset.
- An edit before the next render can leave a list representing an older version. Check the synchronized version before capture and keep pending caret navigation intact.
