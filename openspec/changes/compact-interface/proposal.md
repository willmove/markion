## Why

The current Format menu mixes paragraph structure with inline formatting. The permanently visible menu row also takes vertical space away from the document whenever the tab strip is visible.

## What Changes

- Split block structure and editing commands into Paragraph while Format includes inline styles, formulas, clear formatting, links, and the Images submenu.
- Default to Compact interface and preserve an explicit saved layout choice. The Compact layout has a single in-window menu button, a shared document-tab row, one-click sidebar controls, and direct access to Preferences. Open categories on hover and keep the Outline toggle available in either dock position.
- Move Exit from File to the bottom of the Compact application menu, directly below Help. Leave Standard and native menus unchanged.
- Offer a separate Compact-mode translucency toggle. Use a subtle native backdrop across secondary panes, their rows, and the document tabs where composition supports it. Keep document surfaces opaque.

Non-goals include changing existing shortcut bindings, existing formatting behavior, or native window decoration policy.

## Capabilities

### New Capabilities

### Modified Capabilities

- `chrome-platform`: Add Paragraph and the alternate Compact layout, menu navigation, and window chrome treatment.
- `document-tab-bar`: Keep document tabs and pinned actions available in the shared Compact row, including for a single document.
- `markdown-editing`: Move structural commands to Paragraph and define inline formatting and clearing behavior.
- `theme-preferences`: Persist and apply the interface layout choice and update the heading-depth menu target.
- `ui-i18n`: Localize the new chrome and update heading menu references.

## Impact

Changes span native and in-window menus, workspace layout, preferences, and UI translations. The layout preference flows through the existing app preferences store. Document-version caches, syntax highlighting, and tab-owned editor state remain on their existing paths.
