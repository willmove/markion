## Why

The blank Visual Edit prompt sits in the pane corner, while the first typed paragraph follows the document column. This makes the place to start writing unclear. See [#144](https://github.com/willmove/markion/issues/144).

## What Changes

- Put the localized prompt on the first writing line of the Visual Edit document column.
- Keep the prompt a UI element and preserve the separate examples action.

Non-goal: changing document alignment, width, or editing behavior.

## Capabilities

### New Capabilities

### Modified Capabilities

- `markdown-editing` defines the alignment of the blank Visual Edit prompt.

## Impact

Visual Edit layout. Document text, undo, and per-version caches retain their existing lifecycle.
