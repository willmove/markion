## Why

The macOS v0.7.6 preflight recorded six defects affecting document integrity, export fidelity and Find feedback. Verify the shared unfinished-fence fix on the original inputs and repair the remaining failures.

## What Changes

- Preserve Word bold markup and keep pointer edits outside CRLF pairs.
- Route native panel editing to its focused field and refresh search feedback across tabs.
- Render metadata and notes consistently in the publishing preview, HTML and print.
- Record scoped retests separately from the signed candidate.

Non-goals include changing release policy, packaging or the existing native Word export format.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` — Word clipboard emphasis and CRLF hit testing.
- `chrome-platform` — native file panel shortcuts and Find status ownership.
- `wechat-workspace-content-export` — preview, HTML and print notes and metadata.

## Impact

HTML import, GPUI editing and macOS input routing, browser resources and tests. Preserve versioned Markdown, highlight and text caches. No new workspace UI dependencies.
