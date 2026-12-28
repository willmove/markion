# Design

## Context

Only the first info token selects a diagram backend. Preview and Read already pass ordinary code and diagram fallback text through a memoized highlighter. Visual Edit constructs a diagram source editor lazily and currently displays its projection as plain text.

## Goals / Non-Goals

Keep the authored fence and editing model intact. Avoid inferring Mermaid from arbitrary text, reparsing nested Markdown or adding grammar dependencies.

## Decisions

- Use `mmd` (the existing file extension) and `mermaid-source` (a descriptive alias) as ordinary fence tokens. An extra word after `mermaid` would conflict with existing diagram metadata. A four-backtick fence already protects triple-backtick examples.
- Route displayed Mermaid code through the standalone lexer. Keep diagram dispatch ahead of code presentation, so `mermaid` only reaches the highlighter when source is visible.
- Highlight the existing editable projection inside the lazy payload closure. Map token lengths to projected text, preserving its line endings and final blank lines. Use the same code palette and background for contrast. Keep the existing language/code memoization, diagram keys and per-version document caches.

## Risks / Trade-offs

- Other readers may show the source examples as plain code. Document these language tags as Markion conventions.
- The lexer provides token colors without validating diagrams. Test invalid source, Unicode, indentation and complete fenced examples.
