## Why

A GFM row without a closing pipe can share its last text offset with the gap below the table. The caret appears outside while typing edits the cell, and Up can repeatedly return to this boundary. Paragraph spacing also costs an extra arrow press.

## What Changes

- Keep the caret and text input on the same side of a table boundary, including rows with missing cells.
- Skip structural spacing during vertical navigation in Visual Edit. Preserve extra empty lines, explicit click insertion and an exit below a terminal table.
- Keep source navigation, GFM parsing and the existing table Enter, Tab and Shift+Enter commands intact.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` defines caret placement and arrow movement across block boundaries.

## Impact

The visual editing surface and its GPUI tests. Navigation must preserve source bytes, history and versioned caches. Changes to exported Markdown and source mode are out of scope.
