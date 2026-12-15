## Why

The macOS v0.7.6 retest includes cancelling a conflicted save, undoing the last edit, waiting for disk checks and redoing the edit. An earlier poll can still return “unchanged” after a save has reported a conflict, clear the warning and allow the next poll to erase redo.

## What Changes

- Reject disk observations that predate a newer save conflict on the same tab.
- Cover delayed poll completion and subsequent redo in a deterministic regression test.
- Recheck the macOS conflict paths, Read mode tab position and built-in Word metadata and note order against the original inputs.

Non-goals include changes to export layout, cache policy, save dialogs, packaging or release version.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workspace` requires a newer save conflict to take precedence over an older disk check, including when the saved identity has not changed.

## Impact

Only the application’s per-tab save conflict state and asynchronous disk checks need to change. Preserve cached Markdown, undo data, disk identities and normal reloads of clean tabs. No dependency or preference changes.
