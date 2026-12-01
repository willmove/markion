## Why

Visual Edit's automatic formatting popup can interrupt ordinary selection and can appear far from the highlighted text. Users need an opt-in preference and a placement tied to the selected text.

## What Changes

- Add a localized General Preferences toggle for the selection formatting toolbar, off by default and saved across restarts.
- Position the enabled toolbar beside the actual highlighted text using current Visual Edit geometry.
- Keep the existing context-menu formatting commands available regardless of the preference.

Non-goal — changes to formatting commands or source editing.

## Capabilities

### Modified Capabilities

- `markdown-editing` makes automatic selection formatting opt-in and positions it using the visible selection.
- `theme-preferences` exposes and persists the global toggle.

## Impact

Preferences, localization, and the Visual Edit presentation layer change. Selection and toolbar placement continue to share the existing source mapping and per-version Markdown caches.
