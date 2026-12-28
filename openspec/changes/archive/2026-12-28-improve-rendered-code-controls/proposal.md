## Why

A hyphen inside a long inline code span can look like the boundary between two snippets because each wrap opportunity receives its own spacing and corners. The Visual Edit fence header also makes authors remember and type language identifiers.

## What Changes

- Keep one continuous background and natural glyph spacing within each rendered inline code span while retaining long-line wrapping and source mapping.
- Offer a scrollable language list next to the existing editable field in Visual Edit, including a plain text choice and Mermaid. Keep direct input for custom identifiers and preserve the rest of the fence on selection.

Non-goals include changing Markdown syntax, adding grammars, and changing the read-only fence controls.

## Capabilities

### New Capabilities

### Modified Capabilities

- `document-typography` — specify how inline code decorations behave at potential line breaks.
- `code-and-math` — allow authors to choose or type a fence language in Visual Edit.

## Impact

The shared GPUI prose layout, fence header, transient menus, localized labels and tests change. Opening or dismissing the menu and reflowing text preserve cached Markdown, highlighting and text handles. A language change follows the ordinary versioned document edit path.
