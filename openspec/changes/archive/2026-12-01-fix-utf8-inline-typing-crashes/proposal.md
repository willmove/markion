## Why

Typing a space before a Markdown asterisk can close the editor when the caret follows a multibyte character. The shared input rule tries to detect an auto-paired bullet and can panic before the document receives the edit.

## What Changes

- Check for a literal asterisk on both sides of the caret before converting an auto-paired bullet.
- Verify literal space insertion, caret placement, and undo around Unicode text next to Markdown delimiters in Visual Edit and Source mode.
- Check adjacent input rules and Visual Edit projection for similar crashes and fix any confirmed failures in those paths.

Non-goals include changes to Markdown syntax, input preferences, and rendering behavior.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` covers literal whitespace at Unicode inline boundaries and safe contextual input conversion.

## Impact

The shared input policy and editor regression tests are affected. Document edits keep using the existing checked mutation and undo path, and derived Markdown remains cached per document version.
