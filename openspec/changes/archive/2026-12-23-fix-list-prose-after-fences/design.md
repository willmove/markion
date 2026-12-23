## Context

List text currently accumulates in one draft even after its direct source range ends at a fence. Preview sorts that text before the code. Visual Edit treats the unclaimed trailing bytes as unsupported. Separately, the fallback lexer classifies tokens even when the info string is empty.

## Goals / Non-Goals

Maintain single ownership and document order with existing inline editing, indentation and syntax coloring for named languages. Leave authoring, styling and persistence policies unchanged.

## Decisions

- Partition prose at the parser event boundary. Keep the original list marker and complete subtree extent, and give each following paragraph its own range, rich text and list depth. Handle tight lists where paragraph tags are absent. This avoids trying to recover lost ordering from sorted blocks.
- Reuse paragraph rendering and the existing nested block indentation. Both preview surfaces consume the same cached blocks and Visual Edit maps them to source-backed rows once per version. No extra document scan or view-specific parser.
- Return plain spans before invoking either lexer for missing or blank identifiers. Keep the existing highlight cache key and line splitting.

## Risks / Trade-offs

- Changed boundaries can affect nested lists, caret mapping or adjacent blocks. Exercise tight and loose lists, repeated fences, line endings, Unicode, offsets, neighboring items and editing.
- Verify unlabelled configuration text alongside a named shell sample to catch regressions in either direction.
