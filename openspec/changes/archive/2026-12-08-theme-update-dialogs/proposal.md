## Why

Issue #153 shows that update dialogs can stay light under a dark theme and clip their localized details. Markion already uses a themed in-window dialog for unsaved changes.

## What Changes

- Present updater dialogs with the same themed controls as the unsaved-changes confirmation.
- Fit the title, details, and actions to the available window space, including long translations and error messages.
- Preserve the updater's existing actions and protect an existing unsaved-changes confirmation from a background updater dialog.

Non-goals are changes to release discovery, downloads, signature verification, and installation policy.

## Capabilities

### New Capabilities

### Modified Capabilities

- `release-packaging` gains themed update dialog presentation and dismissal requirements.

## Impact

The updater and unsaved-changes confirmation share a GPUI prompt view. Both use existing localization and theme data. Displaying a prompt leaves document versions and Markdown caches intact.
