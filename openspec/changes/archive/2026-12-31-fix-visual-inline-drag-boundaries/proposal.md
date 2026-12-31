## Why

MAC-01 reproduces on macOS in both the candidate DMG and a local build. Dragging over the visible contents of `**bold**` before other text can select the closing delimiter without the opening delimiter. Copy leaks markup and replacement saves broken Markdown.

## What Changes

- Resolve both ends of a visual text drag consistently for hidden inline wrappers, in either direction.
- Preserve click placement and selections that explicitly include visible syntax.
- Test the rendered selection, clipboard, editing and undo, then exercise the fixed application on macOS with inline and table fixtures.

Non-goals include changing the Markdown parser, file format, keyboard navigation, table layout or release metadata.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` — define which source bytes a drag over hidden inline formatting selects.

## Impact

The visual editor reuses existing projections and the canonical selection. Selection must not mutate content or rebuild versioned Markdown caches. No new dependencies or persistence changes.
