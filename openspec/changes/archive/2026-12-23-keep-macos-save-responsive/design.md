## Context

The picker returned a destination and the selected bytes reached disk. Sampling a new macOS application identity during a privacy request found the entire main-thread sample in the parent directory open after rename. The document write lock and the autosave gate were held at that point.

## Goals / Non-Goals

Preserve the atomic write contract and keep the UI available while macOS asks about access to a directory. Do not grant permissions, change directory selection rules, or move any document mutation across threads.

## Decisions

Use the existing file publication path for document writes, including create-only saves and snapshots. After publication, schedule the macOS best-effort directory open and sync on a system utility queue. A pending open can serve multiple commits to the same directory. Retire the pending entry before synchronizing the handle so a later rename gets another sync. Only a path crosses threads. The task owns no document, lock guard, Git admission or completion callback. Settings and recovery writes retain their current behavior.

The native panel should expose the tested keyboard route. An idle application event loop with a busy picker service is different from a blocked main thread after confirmation. Keep these cases separate during verification.

Solid evidence of dropped clicks in the remote picker calls for an independent input route. Offer a local AppKit text field in the macOS File menu. Require an absolute path or a home-relative path and an existing directory. Show invalid paths or name collisions for correction. Preserve the active document's extension rules. The prompt runs without the system file browser. Reuse the normal save request, identity and version checks, Git admission, retries, recovery and session completion. Always publish as a new file, even when there was no delay, because the text field gives no system replacement confirmation.

## Risks / Trade-offs

As today, the directory operation can fail. Quitting immediately may also interrupt a queued directory sync. The temporary file still receives its full synchronization before rename. A permission prompt from the system or the workspace scanner may still appear. Document identity, versioned caches, syntax memoization, rendering and undo stay on their current paths.
