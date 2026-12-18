## Why

Editing a Split Preview document after a read-only image can abort Markion as a background parse finishes. An Exit menu test also creates its draft with a convenience mutator rejected by the checked-mutation audit.

## What Changes

- Restrict preview completion and debounce callbacks to matching document tabs.
- Exercise image ordering and replacement during outstanding preview work.
- Type the Exit test draft through the focused editor and keep the mutation audit intact.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `image-file-viewing` — isolate document preview work from image tabs.

## Impact

Only preview task routing and test setup change. Preserve per-version caches, one in-flight parse per document, and the existing typing debounce.

Non-goals include changing parsing, release signing, or the audit's exclusions.
