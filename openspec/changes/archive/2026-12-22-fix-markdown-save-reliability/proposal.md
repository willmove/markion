# Reliable Markdown saves

## Why

On macOS, a new note in an open folder can start Save As at the volume root and native text commands can fail in the picker. A temporary Git write barrier also loses the selected destination, and an interrupted sync can leave unrelated new notes blocked indefinitely with the same busy message.

## What Changes

- Start saves in the document folder or current workspace, with a user directory fallback. Keep native filename input, folder navigation, cancellation and confirmation usable on macOS.
- Keep an explicit save pending briefly during Git mutations, with visible feedback and fresh checks before writing. Preserve the draft on cancellation, timeout, conflict or error.
- Limit idle recovery protection to affected paths while retaining exclusive admission during actual Git mutations and protecting the recovery records.

Non-goals include changing sync policy, resolving user conflicts automatically, publishing a release or changing Markdown parsing.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workspace` adds initial folder and native save panel behavior.
- `reliable-file-persistence` adds bounded retries, stale destination protection and save feedback.
- `git-conflict-recovery` distinguishes idle path protection from a running worktree update.

## Impact

The desktop app, macOS native dialog adapter, localization, Git admission and regression tests change. The Git library stays independent of GPUI. Document versions, shared Markdown caches, text handles, syntax memoization and file tree rendering remain unchanged.
