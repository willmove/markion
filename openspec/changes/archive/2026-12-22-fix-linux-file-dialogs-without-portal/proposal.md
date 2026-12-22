## Why

Markion now starts on Kylin V10 23.03 in Wuying, but the session has no desktop portal. GPUI sends every open request to that service and returns an error before a chooser appears. The same user can select folders in Termior, whose async chooser can also use a local desktop dialog.

## What Changes

- Keep the Linux portal as the primary chooser. On desktops without its file chooser, open a local dialog asynchronously for file and directory requests.
- Respect cancellation, selection count, user-facing prompts and the existing workspace and document handlers. Make a missing chooser distinguishable from cancellation.
- Verify both paths and the reported portal-free environment.

Non-goals include changing the graphics backend, installing services on the user's system, redesigning Save As or altering document and workspace state transitions.

## Capabilities

### New Capabilities

### Modified Capabilities

- `workspace` covers native file and folder selection without a Linux desktop portal.

## Impact

Linux path selection, tests and troubleshooting documentation. The existing document version caches, undo history, rendering, text shaping and workspace scan remain unchanged.
