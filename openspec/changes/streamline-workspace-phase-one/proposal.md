## Why

Opening a draft can imply that it already has a saved file. In a large folder the Files panel recomputes its filtered rows during unrelated edits and the 301st match is unreachable by scrolling. Unchanged external checks wake the UI and branch discovery repeats even in the background.

## What Changes

- Give drafts, unsaved edits, local saves and external conflicts distinct feedback. Keep optional, unconfigured tools out of the writing row. Make the full document context available on demand.
- Cache the filtered tree independently of document edits, render a viewport of rows, retain scroll, edit and drop behavior, and let every match be reached.
- Skip idle no-op notifications, use watcher and activation signals for branch discovery and back off background polling while retaining conflict checks.
- Record the four-stage roadmap, tests, native smoke procedure and limits.

Non-goals include new file formats, changing autosave policy, disabling recovery, editing the Markdown model, typography changes, a command palette and release packaging.

## Capabilities

### Modified Capabilities

- `chrome-platform` — compact, accurate save feedback and access to detailed document context.
- `workspace` — full scroll range for bounded tree rendering and safe idle refreshes.

## Impact

Changes are limited to the root GPUI application, localized labels, tests and documentation. Preserve per-version Markdown state, cached text handles, memoized highlighting, lazy tab caches, GPUI-free workspace members, and all pre-save disk identity checks.
