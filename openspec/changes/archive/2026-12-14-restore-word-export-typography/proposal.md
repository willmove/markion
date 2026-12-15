## Why

An editable equation anywhere in a MarkNice article selects the native Word writer. That writer skips the Word alignment and padding adjustments, so short lines stretch across quotes and table text touches borders. Built-in DOCX tables also lack explicit cell margins and the Windows body font differs from the headings.

## What Changes

- Keep quoted text and manually broken prose left aligned in Word while preserving ordinary theme alignment, explicit column alignment and centered display equations.
- Restore MarkNice theme padding in native Word tables and add balanced cell margins to both Markdown and HTML tables in built-in DOCX.
- Fit padded tables to the text column and keep the preview's authored line breaks in built-in Word paragraphs.
- Use Microsoft YaHei for regular text in built-in Windows DOCX while preserving the dedicated code and math formatting.

Non-goals include changing equation conversion, the live preview, Pandoc templates or editor preferences.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `wechat-workspace-content-export` covers stable quote alignment and table spacing across Word export paths.
- `export` covers cell margins and Windows typography in the built-in DOCX writer.

## Impact

Changes affect only the detached Word snapshot, native Word serialization, the local asset manifest and export tests. They introduce no dependency or editor state change and preserve all per-version caches.
