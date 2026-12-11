## Context

The shared preview model derives blocks from Markdown events. Split Preview and Read render quoted children directly. Visual Edit projects the same children into rows with canonical source ranges and quote styling.

## Goals

- Keep thematic breaks within their quote and render each break once.
- Preserve source range ownership and document order across the quote boundary.

## Decisions

- Route thematic break events to the enclosing quote's child flow. Size horizontal lines to the available row width and keep the Visual Edit line's vertical spacing inside the row so the quote border spans it.
- Respect neighboring source ownership where a quoted thematic break is also nested in a list or definition. Keep canonical bytes available to the existing editing paths.
- Preserve the existing per-version caches. Each view continues to consume the shared derived structure.

## Verification

Exercise a multibyte reproduction with both quoted and document-level breaks. Check the order of preview children, the ranges and kinds of visual rows, and the horizontal-line geometry. Cover neighboring block structures that can share a parser range with a rule.
