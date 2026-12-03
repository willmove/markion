## Why

Issue #147 reports that the localized writing prompt disappears in a blank Visual Edit document in the v0.7.1 AppImage. The prompt marks where typing will start and should be available in distributed builds.

## What Changes

- Ensure the release build produces the editable first row for empty Markdown, including after the final character is deleted.
- Use the existing localized prompt and writing-column layout on that row.

Non-goals include changes to prompt wording, startup preferences, and other view modes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `markdown-editing` requires a usable empty Visual Edit row in distributed builds.

## Impact

The fix is in the source-mapped visual model and preserves its shared, per-document-version cache.
