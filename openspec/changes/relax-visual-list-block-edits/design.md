## Context

Block commands share a general transform gate that rejects nested list items and parents with child items. That gate also applies to list-type changes. Source-unit movement rejects both interior and boundary insertion offsets.

## Decisions

- Give list-to-list commands an exact prefix path. Keep the leading indentation and payload. Preserve the content column when possible, shifting explicitly indented continuation and descendant lines only when a new marker changes that column.
- Reuse the list-subtree parse check after preparing the replacement. The grip and context menus expose the same list conversions, and the checked edit transaction owns version validation and history.
- Accept valid existing source-unit boundaries as empty edits. Translate unsupported block commands as unavailable actions with a source-edit alternative.
