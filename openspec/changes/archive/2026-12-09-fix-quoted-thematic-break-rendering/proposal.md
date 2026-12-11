## Why

A Markdown thematic break inside a blockquote escapes the quote in the derived preview model. Its overlapping source range can expose the same authored markup twice in Visual Edit. The horizontal-line layout can also leave a valid document-level break invisible.

## What Changes

- Keep a quoted thematic break in authored order with the other children of its blockquote.
- Render quoted and document-level thematic breaks as horizontal lines in their respective containers.

## Capabilities

### New Capabilities

### Modified Capabilities

- `markdown-editing` — Include thematic breaks in the ordered, source-mapped blockquote flow.

## Impact

Shared preview derivation, horizontal-line layout, and Visual Edit regression coverage. The existing versioned Markdown caches continue to serve both surfaces.
