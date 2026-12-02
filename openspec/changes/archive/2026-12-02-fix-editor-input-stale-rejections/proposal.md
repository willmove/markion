## Why

Backspace can refuse to delete an authored blank line after a structural edit in Visual Edit or Source. Backspace and forward Delete both pass the range they just calculated to the platform text callback, which can reject it using the last version reported to the operating system.

## What Changes

- Apply editor commands using their current source selection or byte range. This covers Backspace, Delete, and the surrounding text replacement commands that share the input path.
- Keep explicit platform ranges and IME composition bound to their document and version. Internal edits leave the platform's previously reported version available for validating a later callback.
- Use the existing checked mutation, undo, and per-document-version cache paths.

**Scope** covers text replacement and stale-input detection. Native input, Markdown structure, and inline editing keep their existing behavior.

## Capabilities

### New Capabilities

### Modified Capabilities

- `markdown-editing` — honor current-document editing commands after an intervening edit and protect against genuinely stale platform ranges.

## Impact

Root app keyboard commands, GPUI text input handling, and mutation regressions.
