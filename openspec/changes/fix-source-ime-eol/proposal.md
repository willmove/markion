## Why

When Chinese composition starts at the end of a Source line, macOS can display the candidate list at the screen origin. The input service can ask for the new marked range before the next paint, when the previous shaped line only reaches the insertion point.

## What Changes

- Resolve geometry for the active marked text from its painted insertion point, including requests made before repaint.
- Exercise line-end preedit, UTF-16 positions, scrolling and ordinary range queries.
- Non-goals include changing text mutations, platform bindings, Visual Edit and the per-version Markdown or shaping caches.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` — specify composition geometry during the gap between an edit and repaint.

## Impact

Only Source and the source pane in Split Preview use this geometry. No new dependencies or persisted state.
