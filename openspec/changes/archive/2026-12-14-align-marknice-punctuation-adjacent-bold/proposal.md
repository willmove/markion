## Why

MarkNice currently loses the desktop bold setting during launch. Its WeChat preview leaves stars visible around quoted phrases and can apply bold to prose between two separate spans.

## What Changes

- Capture the active document's punctuation-adjacent bold preference for each publishing session.
- Apply it to both ends of strong emphasis in the browser preview and its rich output, including after local edits.
- Preserve the exact Markdown, offline operation, independent sessions and per-version desktop caches.

Non-goals include a second settings store, live synchronization with open tabs and changes to the hosted MarkNice project.

## Capabilities

### New Capabilities

### Modified Capabilities

- `wechat-publishing-workspace` inherits the desktop strong emphasis option at launch.

## Impact

Markion snapshot construction, the local document payload, bundled Markdown extensions, browser self-tests, documentation and bundle digests.
