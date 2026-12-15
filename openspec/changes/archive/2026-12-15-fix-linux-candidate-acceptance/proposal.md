## Why

Linux acceptance of ec21493 showed misplaced footnotes in LibreOffice, a metadata title in the article, lost reading positions, and clipped conflict details. Undoing the last edit during an unresolved external conflict also let a background reload erase redo history.

## What Changes

- Assign native Word notes in reference order and keep YAML metadata out of article paragraphs and automatic contents while retaining document properties and cover settings.
- Preserve each dormant tab's preview position when the document is unchanged.
- Present readable Linux conflict details and keep redo available across background checks during unresolved conflicts.

Non-goals include changing the MarkNice writer, platform packaging, unrelated clean-file reloads, and native Windows or macOS prompts.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `export` keeps metadata separate from the article and assigns native notes in reading order.
- `tab-memory-lifecycle` preserves the preview anchor through dormancy.
- `workspace` keeps conflict actions readable and protects pending redo from implicit reload.

## Impact

Changes affect the built-in DOCX serializer, tab state, external file checks and Linux prompt presentation. Preserve document-version caches, lazy reactivation, undo history, and the existing disk identity and stale-answer checks. No dependency or stored configuration changes are needed.
