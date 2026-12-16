## Why

LNX-076-01 crashes Visual Edit on open when an unclosed code fence consumes definitions appended for inline parsing. Both the 11-byte reproducer and the original 04-rendering.md terminate the v0.7.6 Linux candidate before the user can edit the document.

## What Changes

- Keep synthetic link and footnote definitions outside code payloads and source mappings.
- Exercise both recorded inputs through document derivation and verify ordinary prose references still resolve.

Non-goals include changing Markdown syntax, the document cache, packaging, or release status.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` — specify the boundary between document-scoped definition lookup and editable unclosed fences.

## Impact

The change is confined to Visual Edit derivation and regression coverage. Per-version derived state, sharing, history and public APIs stay unchanged.
