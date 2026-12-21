## Why

After switching from Visual Edit to Source, Down on the blank line below a table can leave the caret stuck. Up can land at the end of the table row even when the caret started at column zero.

## What Changes

- Use logical source lines for Up, Down and their Shift variants in Source and the source pane of Split Preview, including after a mode change.
- Preserve Visual Edit navigation and cached Markdown state.

Non-goals include changing table insertion, parsing or text layout.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` covers vertical movement from blank source lines across view changes.

## Impact

The GPUI keyboard handler and its regression tests. Document versions, undo history and per-version derived data stay intact during movement.
