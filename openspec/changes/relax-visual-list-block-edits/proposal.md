## Why

Visual Edit rejects all format changes for nested list items and parents with children, even when a list-style change can be scoped to that item. Dropping a block where it already sits can also surface the same warning.

## What Changes

- Let a user switch exact list items between bullets, numbering and tasks while retaining the item's text and descendants.
- Treat dropping a block at its current boundary as a no-op. Use a neutral message for unsupported block commands.

## Capabilities

### New Capabilities

### Modified Capabilities

- `markdown-editing` permits scoped list format changes and handles no-op reorder attempts.

## Impact

Grip and context-menu operations use the same exact list edit and canonical Undo path. Invalid ranges and stale document targets still fail validation.
