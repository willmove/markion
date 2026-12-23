## Why

On macOS, selecting a folder from Recent Places in Save As can leave a visible, enabled Save button that ignores clicks. The user needs to finish the operation in the original native panel.

## What Changes

- Preserve pointer input in the macOS native save panel across recent directory selection, pauses and focus changes.
- Check the result using mouse events and independent disk and session observations. Keep Save, Cancel and native replacement confirmation intact.

Non-goals include changing system preferences, synthesizing input in the product, replacing the system browser, and changing the document or Git save protocol.

## Capabilities

### Modified Capabilities

- `reliable-file-persistence` covers mouse operation of the macOS native panel after choosing a recent directory.

## Impact

The macOS presentation code and native verification procedure are in scope. Document identity, versioned caches, undo, recovery, extension handling and other platforms keep their existing behavior.
