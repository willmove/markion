## Why

Native Word import requires a Markdown destination before users can inspect and edit the conversion. Dropping a Word file onto the editor also misses the native importer.

## What Changes

- Open reviewed Word conversions in new, unsaved Markdown tabs with the source stem as the suggested filename.
- Send DOCX files dropped onto editor and preview panes through the native conversion and review flow.
- Include supported embedded images in the draft. Retain the managed save flow when embedding would exceed the Markdown size limit.

## Capabilities

### New Capabilities

### Modified Capabilities

- `docx-import` gains draft opening and OS drag-and-drop entry points.

## Impact

The native importer, external drop routing, localized conversion report, and tab save suggestions change. Drafts use the existing document version, preview, syntax-highlight, and text-handle caches.

**Non-goals** are additional Word formats and changes to the MarkNice browser importer.
