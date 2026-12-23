# Keep macOS Markdown saves responsive

## Why

On a fresh macOS launch, the system allowed a selected Markdown file to be written. Opening the containing folder to synchronize it then held the main thread inside a privacy prompt, leaving both the UI and the save incomplete. A separate report concerns unreliable mouse navigation before confirmation.

## What Changes

- Keep the best-effort parent directory synchronization of published documents off the macOS editor thread and outside the lifetime of the document write lock.
- Preserve file synchronization, atomic publication, external-change checks, Git admission and recovery semantics.
- Show the direct folder shortcut and Escape in the native Markdown save panel so a user can navigate without clicking the folder list.
- Add a macOS File menu action for saving to a new path in a local text field. The system file browser remains the default. A physical selection in Recent Places also triggered growing cursor work in a standalone AppKit control.

Non-goals include changing privacy settings, replacing the default system picker, repairing AppKit internals, or changing permissions and Git policy.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `reliable-file-persistence` covers macOS save progress during a directory access prompt and a create-only path independent of the remote picker.

## Impact

The document writer, native save hint, translations and tests change. General atomic writes, caches per document version, Markdown parsing, syntax memoization and rendering remain unchanged. No release is involved.
