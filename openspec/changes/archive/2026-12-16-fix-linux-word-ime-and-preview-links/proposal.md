## Why

Linux acceptance of 030af93 found that Writer counts repeated footnote marks as new notes (LNX-076-02), X11 candidate windows can appear far from the editor (LNX-076-03), and the first short preview click can disappear (LNX-076-04).

## What Changes

- Cross-reference the first native Word footnote for repeated uses.
- Supply current caret geometry to XIM when composition starts.
- Handle preview press and release even within one frame and preserve drag selection.

Non-goals include altering other export backends, input method preferences, document persistence, version numbers or release automation.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `export` — repeated note numbering in office readers.
- `markdown-editing` — X11 composition positioning and preview gestures.

## Impact

Changes are confined to DOCX serialization, the vendored GPUI X11 client, preview input, tests and acceptance records. Per-version Markdown state, text handles, highlighting caches and GPUI-free member crates are preserved.
