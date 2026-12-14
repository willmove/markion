## Why

Word export currently prints Mermaid source, and even the bundled sample's mean formula can appear as TeX. MarkNice also misses fenced math in preview and flattens equation layout on Word download.

## What Changes

- Embed rendered Mermaid diagrams in desktop DOCX, respecting the text-only image setting.
- Preserve editable Office equations for supported expressions, render further valid expressions visually and fall back to exact source on local failure.
- Recognize Mermaid and math fences in the offline publishing preview. Include rendered diagrams and formulas in the Word download from the current browser edits.
- Cover both DOCX packages, invalid input, mixed prose, and code isolation in tests.

Non-goals include replacing the Word importer, changing the editor's native preview or redesigning the publishing themes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `code-and-math` — align the DOCX fallback reference with the export specification.
- `export` — define diagram embedding and the Word equation fallback order.
- `wechat-publishing-workspace` — render local browser diagrams and math with source fallback.
- `wechat-workspace-content-export` — retain their layout in Save as Word.

## Impact

The desktop writers reuse cached Markdown and existing headless renderers. The checked-in workspace, sync script, offline dependency manifest and browser tests change. Browser edits stay in the tab. No keystroke-path work or document cache changes are required.
