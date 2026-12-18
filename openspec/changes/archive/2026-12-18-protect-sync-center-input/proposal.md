## Why

The Backup and Sync center covers a document while the editor can still hold keyboard focus. On macOS, entering text in File History modified the covered note. Autosave could persist those unintended edits.

## What Changes

- Guard document edits, including composition and undo, while the center or onboarding covers the editor.
- Route Close and Escape through the same dismissal path and return to the editor for an explicitly approved version restore.
- Non-goals include changing sync policy, repository locks, or document caches.

## Capabilities

### New Capabilities

### Modified Capabilities

- `git-sync` governs input while the sync center is open.

## Impact

Desktop input handling and history restoration. No schema, serialization, or derived Markdown cache changes.

## Related input routing defect

Shortcut capture detects a conflicting Command-O but lets macOS open the file picker. Extend `keyboard-shortcuts` to consume captured combinations before the native menu can act. Scope is limited to active capture.
