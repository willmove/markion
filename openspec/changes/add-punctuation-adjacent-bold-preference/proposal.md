## Why

CommonMark can leave bold markers visible when punctuation immediately precedes the closing double asterisks and the next word starts immediately after them. A preference lets users render this construction in continuous prose without adding spaces to their Markdown.

## What Changes

- Add a localized, persistent toggle in General Preferences, off by default.
- When enabled, recognize a closing double asterisk in this position and use the resulting strong emphasis in Visual Edit, Split Preview, and Read.
- Apply changes to open documents immediately while preserving source bytes, edit history, and cached derivation between changes.
- **Non-goals** — Expanding other emphasis delimiter rules or configuring external Markdown engines.

## Capabilities

### New Capabilities

### Modified Capabilities

- **`markdown-editing`** — Optional strong-emphasis closing rule shared by rendered document modes.
- **`theme-preferences`** — Localized toggle and its persistence, defaults, and reset behavior.

## Impact

General Preferences, preferences storage and localization, the application Markdown parser, and cached preview and Visual Edit derivations.
