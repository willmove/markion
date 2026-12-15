## Why

Windows can reload the disk version when someone selects Save a Copy, losing their unsaved draft. Browser Word export also leaks YAML into the contents and drops Markdown footnote bodies.

## What Changes

- Give each external conflict choice a distinct native result and guard against applying it to another document.
- Exclude delimited YAML metadata from the Word article and keep referenced notes as native Word footnotes.
- Cover the Windows action mapping and inspect the generated OOXML in offline browser tests.

Non-goals include changing the package version, publishing, changing the native Word writer, or changing the editor and clipboard formats.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `reliable-file-persistence` — distinguish conflict decisions and protect the original on copy.
- `wechat-workspace-content-export` — preserve article boundaries and notes in browser DOCX.

## Impact

The change affects the document prompt, local MarkNice export scripts, their integrity manifest and regression tests. Document version caches, syntax memoization and workspace dependencies remain unchanged.
