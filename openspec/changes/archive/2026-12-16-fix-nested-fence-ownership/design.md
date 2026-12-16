## Context

The parser closes a nested fence before its enclosing list item or footnote. Root blocks are sorted by offset, but quoted children currently get sorted only for rules. The visual projection also expands quoted rows back to the beginning of their line. A footnote currently covers its entire subtree even when a code block is emitted separately.

## Goals / Non-Goals

Keep canonical bytes editable in authored order. Retain the existing link resolver, block editors and source-backed fallback for unsupported syntax. No new parsing pass or view state is needed.

## Decisions

- Order quoted children by source offset before deriving views. Give a shared opening line's prefix to the list item and a continuation line's quote prefix to the nested block. Sorting alone leaves overlapping visual rows.
- Stop direct footnote prose at a separately emitted fence, keeping the marker and preceding link together. Allow following paragraphs to flow in source order. Filtering repeated strings at paint time would leave ambiguous editing ranges.
- Use the existing per-version preview to derive visual rows. Keep the debug overlap assertion and test both modes, including a full parse after editing.

## Risks / Trade-offs

- Offsets can drift with indentation, CRLF or multibyte text. Assert exact coverage and compare saved bytes after undo.
- A closed fence can have following content. Exercise that case and preserve the independent document-wide footnote lookup.
