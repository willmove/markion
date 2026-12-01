## Why

A fresh writing session begins with a full syntax demonstration. Launching a single file starts with a folder pane, while restoring a workspace reads every saved text file on the UI thread before returning to the selected tab.

## What Changes

- Start with an editable blank draft and offer the existing localized examples gallery directly from it.
- Use the launch context to choose Files visibility until a user chooses a layout. Honor previous explicit settings.
- Restore the active document first and read other saved tabs asynchronously while retaining saved order and current edits.
- Compare native Windows launch-to-first-edit behavior and document the measurement boundary.

Non-goals include redesigning the status bar, changing inline editing defaults, or changing per-version Markdown caches.

## Capabilities

### New Capabilities

### Modified Capabilities

- `markdown-editing` moves the Markdown tour out of the initial draft.
- `workspace` defines active-first startup restore and context-aware file navigation.
- `bundled-examples` exposes the gallery from the blank draft.

## Impact

Desktop startup, session loading, preferences migration, the empty editor, and Windows launch verification. Text, undo and derived Markdown state continue to belong to each document.
