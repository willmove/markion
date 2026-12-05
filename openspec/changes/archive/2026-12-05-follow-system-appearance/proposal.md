## Why

Users whose operating system switches between light and dark appearance currently have to change Markion's theme by hand. [Issue #151](https://github.com/willmove/markion/issues/151) asks Markion to follow that setting. The existing Paper and Ink palettes and GPUI's appearance notifications make this a focused addition.

## What Changes

- Add an opt-in **Follow system appearance** switch above the theme swatches in Preferences → Appearance. Use Paper for light and Ink for dark at startup and when system appearance changes while Markion is open.
- Remember the user's manual theme across automatic changes and restarts. Turning the switch off restores that theme. Choosing a swatch or using Cycle Theme switches back to manual selection.
- Default to manual selection for new and existing configurations. Reset Preferences restores manual Paper. On desktops where GPUI has no color-scheme preference, automatic mode uses Paper.
- **Non-goals** for the first version include configurable light/dark pairs, app-managed schedules, changes to the separate code-block color preference, and OS-wide appearance controls.

## Capabilities

### New Capabilities

### Modified Capabilities

- `theme-preferences` covers the follow-system switch, effective theme selection, and persistence of the manual theme and follow-system mode.

## Impact

The change touches app startup, theme application, Appearance preferences, localized strings, and the existing `config.toml` save/load path. It uses the app's vendored GPUI appearance API. Native verification covers Windows, macOS, and Linux on Wayland and X11 with a compatible desktop portal. Theme changes use the existing presentation path and preserve Markdown versions, shared derived data, and memoized syntax highlighting.
