## Why

In a command-heavy handbook, permanent headers and duplicate list indentation push instructions off screen. The current inline styling, outline tracking and source-only counts make it hard to scan commands and locate the corresponding prose.

## What Changes

- Compact the shared fenced code layout, reveal actions on hover or editing focus, remove redundant container indent in Visual Edit and improve shell token contrast.
- Give inline code a monospace treatment and prefer wrapping short identifiers as a unit. Reduce heading and ordinary quote overhead and offer compact spacing.
- Offer an automatic code palette, optional visual source line references, optional Read outline tracking and a labelled reading count alongside the existing source metrics.

Non-goals include changing files, export formatting, editor shortcuts, or overriding a stored light or dark code choice.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `code-and-math` — compact fences, actions, indentation and shell highlighting.
- `document-typography` — code family for inline code, wrapping and compact prose rhythm.
- `theme-preferences` — automatic palette, spacing shortcut, visual line references and Read tracking.
- `tables-outline` — optional viewport-based highlighting in Read.
- `chrome-platform` — distinguish reading units from source counts.

## Impact

GPUI document rows, syntax highlighting, display preferences, localization and status details. Keep source offsets, editing and per-version caches intact. Reuse measured list geometry and memoized tokenization. No new dependencies.
