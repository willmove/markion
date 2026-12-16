## Why

On macOS 27.2.1, the integrated 72ca8ee binary reproduced three candidate failures. In Word import → Go to Folder, Cmd+V with QA076 and a one-second autosave turned Baseline plus LF into QA076Baseline plus LF. Clicking right of A in A CRLF B CRLF then typing x produced 41 0d 78 0a 42 0d 0a in both editing surfaces. Switching from three needle hits to a tab without hits left the bottom count at three.

## What Changes

- Route native editing commands through the first responder, keep pointer endpoints outside CRLF and refresh Find feedback on tab changes.
- Retain the existing upstream unclosed fence fix, verified on the 18-byte example.

Non-goals include changing newline storage, changing auto-save policy or redesigning search.

## Capabilities

### Modified Capabilities

- `markdown-editing` — protect modal input and pointer boundaries.
- `chrome-platform` — keep visible search feedback current.

## Impact

Root native menu wiring, pointer-to-source mapping and existing match state. No Markdown or tree cache invalidation during pointer placement.
