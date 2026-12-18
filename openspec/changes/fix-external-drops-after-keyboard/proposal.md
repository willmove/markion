## Why

An external file drag can be acknowledged by AppKit while the editor opens nothing if the last event inside the window was a keystroke. GPUI suppresses hovered hitboxes in keyboard modality.

## What Changes

- Treat native drag entry, movement and submission as pointer input during hit testing.
- Cover the keyboard-to-file-drop transition through the actual GPUI event dispatcher.
- Non-goals include changing supported extensions, target panes, open preferences or per-version Markdown caches.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workspace` needs consistent drop targeting after keyboard use.

## Impact

The vendored GPUI input dispatcher and the editor regression suite are affected. There are no storage changes.
