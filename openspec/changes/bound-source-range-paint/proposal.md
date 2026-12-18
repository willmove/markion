## Why

The local arm64 candidate at 9ae2fabe leaves the Select All highlight on screen for seconds while jumping to the end of a 1 MiB source document. Selection prepaint sums all preceding row heights for each selected row. Search repeats a document walk for each match.

## What Changes

Reuse one frame of wrapped row positions and bound range painting to the clip in both Source and Split.

Non-goals include changes to wrapping, matching, selection ownership, command behavior and file formats.

## Capabilities

### Modified Capabilities

- `markdown-editing` requires viewport-bounded source selection and hit painting.

## Impact

The GPUI source element reuses its existing layout data. Document versions, per-version Markdown caches, highlight memoization, text handles and undo entries remain untouched.
