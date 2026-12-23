## Why

Instructions following a fenced command in a list move above it in Read and Split Preview. Visual Edit shows the same prose as literal Markdown, and unlabelled configuration examples acquire spurious syntax colors.

## What Changes

- Preserve each list item's opening text, fences and continuation paragraphs in source order, including text between consecutive fences.
- Render continuation prose as editable rich text with the item's indentation and no extra marker.
- Honor the existing plain-text rule for unlabelled code while retaining named-language highlighting.

Non-goals include typography, spacing, themes, controls, statistics, and changes to authored documents.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` — specify ownership, order and inline formatting of list prose after fences across all three rendered views.

## Impact

The Markdown parser and the shared preview and visual block model carry this information. The highlighter implements the existing `code-and-math` contract. Keep per-version derivation, text handles and the language/code highlight cache intact. No new dependencies.
