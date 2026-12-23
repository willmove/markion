## Context

On macOS 27.2.1 the location popup can leave an on-screen window owned by the system save service at exactly the sheet bounds. In a minimal AppKit app, clicking Save succeeded with that window in front of the sheet. After application reactivation, the sheet and document window were above the service. The host received mouse down and up but no completion. This also reproduced outside GPUI with application-modal and modeless panels.

## Goals / Non-Goals

Preserve one native save sheet, the original keyboard focus, the system overwrite prompt and the asynchronous save request. Use public APIs on Markion windows only. Keep mouse simulation and inspection of window order confined to tests.

## Decisions

Observe key-window transitions for the presented sheet. While it is key, give a normal-level sheet one level above its parent, below floating panels. Return to the normal level on resignation and repeat the transition on every reactivation. AppKit propagates this change to the remote service. A static level set before presentation, resetting cursor regions, refreshing visible columns and reordering the host alone all failed the switched-window control. An immediate restoration at activation also reproduced the failure.

Use the notification sender on the main thread. Scope registration and cleanup to one outstanding panel. Retain the regular picker completion, cancellation, file-type validation and document save path. No change to derived state or versioned caches.

## Risks / Trade-offs

- Ordering another application's windows would be intrusive. Only an active Markion sheet at the default level qualifies. Restore the level on loss of key status and remove observers on every exit.
- System behavior varies between macOS releases. Limit the change to macOS 27 and newer, and exercise real pointer events through the location popup. An accessibility button action could hide a regression.
