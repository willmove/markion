## Why

Markion restores the previous session on ordinary launches. [Issue #141](https://github.com/willmove/markion/issues/141) asks for a persistent preference so users can start with a blank document, a chosen file, or a chosen workspace instead.

## What Changes

- Add a localized Startup section to Preferences → General with Restore previous session, Blank document, Open a specific file, and Open a specific folder.
- Save the preference and any selected path in `config.toml`. Keep session restore as the default and apply changes on the next launch.
- Give an explicit CLI file or folder priority. If a configured target is unusable, open a blank draft with localized feedback.

Non-goals include additional session profiles and new document formats.

## Capabilities

### New Capabilities

### Modified Capabilities

- `workspace` adds startup preferences and makes document and workspace restoration conditional on the effective startup choice.

## Impact

Desktop startup, Preferences → General, configuration storage, and UI localization. Opening a startup document uses the existing load pipeline and per-version Markdown caches.
