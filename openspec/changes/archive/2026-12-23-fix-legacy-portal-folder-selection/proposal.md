## Why

Focal's FileChooser v2 accepts OpenFile but ignores its directory option. Choosing a workspace instead opens a file picker. This is a separate failure from the missing-service case.

## What Changes

- Check the portal's directory capability before showing a chooser for Open Folder.
- Keep working file requests, supported directory requests, cancellation and access denial on their existing paths.
- Prevent the UKUI save dialog from appending a second extension to a complete filename. Keep file type guidance and normal extension handling.
- Non-goals include adjusting renderer selection, suppressing logs and changing how a workspace opens.

## Capabilities

### Modified Capabilities

- `workspace` covers Linux desktops whose portal supports files only and UKUI's Save As behavior.

## Impact

Linux GPUI chooser dispatch, the UKUI save panel and their regression checks. Document versions and Markdown caches stay unchanged.
