## Why

On Linux a saved Source shortcut can disappear on the next preference write. After moving through a long draft, typing a short burst can leave the desktop waiting tens of seconds for the last character to reach disk. The same checks exposed clipped delivery summaries and a save prompt after undoing the first edit of a new blank draft.

## What Changes

- Preserve the existing Source/Split binding when it owns the factory Paste Plain Text chord, maintaining one dispatch target and consistent labels.
- Bound work when revealing and editing distant visual rows, keeping cached per-version Markdown, inline ranges, syntax highlighting and shared text handles intact.
- Make export review details readable at desktop scaling and restore the clean state on undo to a pristine untitled draft.
- Add focused regressions, a matched Linux comparison and workspace verification.

Non-goals include changing Markdown semantics, replacing the renderer, introducing a new shortcut default, changing IME protocols or changing save durability.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `keyboard-shortcuts` — preserve existing ownership of the plain paste chord.
- `engineering-quality` — keep distant visual caret moves and following input local to the viewport.
- `export` — keep review details and actions reachable in constrained windows.
- `markdown-editing` — restore the prior modified state for untitled undo and redo.

## Impact

The application keymap, visual viewport, history and delivery UI change. No new dependencies, config schema or file formats.
