## Why

Typing a URL and then a space in a Source code fence rewrites code as a Markdown link. The input handler only checks for restricted fields in Visual Edit. Existing coverage sends the URL and space in one event, which cannot trigger this whitespace rule.

## What Changes

- Honor restricted payloads for pairing and link conversion across Markdown editing surfaces.
- Check field ownership only for a proposed transformation, preserving versioned caches and ordinary typing performance.
- Non-goals include changing URL recognition, adding a parser, or altering IME and paste semantics.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` — clarify literal typing in dedicated payloads when editing source.

## Impact

One shared input boundary and focused regression tests. No change to storage, file formats, or external APIs.
