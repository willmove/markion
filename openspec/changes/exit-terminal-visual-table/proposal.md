## Why

When a GFM table is the final block in Visual Edit, Enter in its last cell has no next cell or block to move to. In a new document containing only a table this leaves no obvious keyboard path to resume writing (issue #158).

## What Changes

- Make Enter in the last cell of a terminal table with no following visual row create and focus a blank paragraph after the complete table.
- Protect the table boundary when writing into an existing gap, including after moving Up from the new paragraph. Preserve following content, LF/CRLF and undo.
- Keep navigation read-only and retain cell traversal, Tab row insertion and Shift+Enter cell breaks. Source mode is out of scope.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `tables-outline`: define the terminal-table continuation on Enter.

## Impact

Visual Edit table input and regression tests. No file-format, settings, dependency, or source-mode changes.
