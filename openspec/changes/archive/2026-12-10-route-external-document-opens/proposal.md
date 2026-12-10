## Why

[Issue #156](https://github.com/willmove/markion/issues/156) asks Markion to reuse an editor window when users open documents from their file manager. Users also need a consistent, safe default for opening documents from inside Markion.

## What Changes

- Add a default-on Single-instance behavior preference. When enabled, external document requests reuse a running Markion window and bring it forward.
- Open multiple requested documents as separate tabs in one window and focus tabs that already contain a requested file.
- Keep Open documents in current tab as an opt-in preference. Change the default for unset values to opening a new tab and honor saved choices. Replacement remains limited to a clean tab and a single external document.
- Accept multiple launch paths and register Markdown with desktop package metadata where required for file-manager delivery.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `workspace`: external file delivery, startup and behavior in a running window.
- `markdown-editing`: new-tab default and safe optional tab replacement.
- `theme-preferences`: localized and persisted preferences for external routing and tab targeting.
- `release-packaging`: Markdown document handler metadata for native desktop packages.

## Impact

Desktop startup, window activation, file-open routing, preferences, and package metadata. Opened documents continue to use the existing tab model and per-version Markdown caches. Changing the default application for Markdown is outside this change.
