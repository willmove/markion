## Why

In the 6ec632d Linux packages, a quoted list marker can appear again after a fence (LNX-076-05). A footnote can display the same code in its prose and in a code row (LNX-076-06).

## What Changes

- Keep the marker before the code in quoted lists, with distinct editable source ranges.
- Give nested code a single owner while preserving footnote labels, resolved links and subsequent prose.
- Exercise the four recorded reproductions, edited variants and the previous crash inputs.

Non-goals include changing Markdown syntax, storage, application version or release policy.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` covers source ownership and rendering of nested fences.

## Impact

Preview and Visual Edit share the existing versioned Markdown derivation. The fix keeps caches, history, file bytes and dependencies unchanged. Package evidence is collected separately on UOS X11.
