## Context

The menu registry currently leaves Ctrl/Cmd+P free. An existing profile can already assign it to a different action. Files has a flat scanned tree and cached visible projection. Sessions hold paths, layout and recent workspaces. The Visual Edit and Read lists are initialized lazily.

## Goals / Non-Goals

One temporary overlay supports typing and composition without changing the active document until confirmation. Keep selection, undo and the existing four modes. Retain one local reading anchor per recently visited saved path. Do not index file bodies or add a global keyboard hook.

## Decisions

- Share GPUI menu descriptors and dispatch through existing actions with the editor focused. The shortcut registry supplies the new customizable key. If a valid old override owns it, leave Quick Open accessible in View. Check fixed navigation and redo aliases as well as the effective map. A second command table would drift from localized menus.
- Use an independent single-line IME input and a virtual list. Reuse file-tree invalidation and cache folded names and paths separately from result indices. Build this projection only on demand. Filter in memory and reject stale paths or heading versions. Use tabs and recents first, retain the original focused handle for cancellation. No new asynchronous search jobs or synchronous file reads on query changes.
- Keep pins and bounded path identities with paragraph fingerprints, offsets and fallback information in the existing atomic local session. Avoid storing excerpts. Capture at navigation and orderly exit, restore on activation once the appropriate surface is ready. Prefer matching content after insertion over blindly applying a byte offset. Respect dirty work, explicit navigation and IME. Follow known moves and do not guess external moves. Offer controls to disable and clear positions.
- Route pin selection through existing workspace switching and preserve dirty tabs. Allow explicit removal even when the root is gone.

## Risks / Trade-offs

- Duplicate paragraphs → prefer the closest matching location, fall back to a nearby heading or a bounded offset.
- List refresh during interaction → invalidate the search projection and check the chosen identity before activation.
- Keyboard leakage → isolate editor actions while the input owns focus and test real Pinyin as well as simulated events.
- Large trees → retain a single disposable projection and build only visible result rows.

## Migration Plan

Older sessions start with no pins or positions and reading memory enabled. Missing and invalid paths cannot replace an open draft. Older builds ignore extra session fields. Reverting the changes may drop navigation metadata only.
