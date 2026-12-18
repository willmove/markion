## Why

In the arm64 9fad38d7 candidate, scrolling a 1 MiB source file, selecting all and moving right leaves the screen near the start. The next 96 characters append correctly but remain out of view even after saving.

## What Changes

- Reveal an offscreen source caret after keyboard navigation or an edit in Source and Split.
- Preserve manual scroll until another such action and leave typewriter centering in charge when enabled.

Non-goals include changing input grouping, document contents, preview layout and scroll preferences.

## Capabilities

### Modified Capabilities

- `markdown-editing` requires the source insertion row to be visible after navigation and editing.

## Impact

Only per-tab presentation state changes. Reuse wrapped geometry without rebuilding derived Markdown data, invalidating highlight caches or changing the document version.
