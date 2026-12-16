## Why

A browser preview can outlive the original draft. The author needs to know which revision it represents and which images require manual handling.

## What Changes

- Present capture time, unsaved state and session-only editing boundaries before handoff and in the browser.
- Identify local image occurrences and let the author return to the source without granting browser write access.

Non-goals include changing the Markdown source format, sync policies, or release packaging. Preserve per-version caches.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `wechat-publishing-workspace` — Explain the local MarkNice handoff.

## Impact

Desktop application, focused regression tests, validation material and user documentation.
