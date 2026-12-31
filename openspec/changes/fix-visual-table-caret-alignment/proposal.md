## Why

Windows candidate V090-R01-01 reproduces a click between two Chinese characters inserting at the end of a right-aligned table cell. The caret can remain in blank space even after keyboard movement.

## What Changes

- Match pointer placement, caret, selection, marked text and navigation to the painted line in Visual Edit table cells.
- Resolve clicks to the nearest insertion boundary, including the trailing edge of the cell text.
- Cover aligned cells in GPUI tests and retest the original Windows fixture.

Non-goals include changing Markdown syntax, dependency versions, release metadata or publishing a release.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tables-outline` — specify insertion and paint behavior at aligned text boundaries.

## Impact

The app reuses shaped text and the existing display-to-source projection. No document mutation, undo, versioned Markdown cache or storage changes are needed for placement.
