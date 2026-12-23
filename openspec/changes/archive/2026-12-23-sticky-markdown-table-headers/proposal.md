## Why

When a long Markdown table scrolls past its first row, readers lose the column labels and have to scroll back to interpret later values. [Issue #161](https://github.com/willmove/markion/issues/161) reports this in all three rendered views.

## What Changes

- Keep the header of a GFM pipe table at the top of its pane while scrolling through its body. Let the table's bottom edge push the header out.
- Preserve the grid's column widths, styling, selection, and Visual Edit interactions when the header moves.
- Non-goals include a new preference, HTML tables, source text, and exports.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tables-outline` gains sticky GFM table headers in Visual Edit, Split Preview, and Read.

## Impact

The GPUI table renderers and their tests change in the root app. Scrolling reuses existing per-version Markdown state and text handles. No parser, document model, persistence, or dependency changes are needed.
