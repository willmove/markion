## Why

Markion's follow-system appearance mode currently hardcodes Paper for light sessions and Ink for dark sessions. [Issue #155](https://github.com/willmove/markion/issues/155) asks for users to choose which light and dark themes automatic switching pairs together from Markion's built-in and custom theme catalog.

## What Changes

- Persist separate configurable light and dark themes (`system_light_theme`, default `Paper`; `system_dark_theme`, default `Ink`) in `config.toml` alongside `follow_system_appearance` and the manual theme.
- Resolve startup, live system appearance changes, and custom-theme refreshes through the configured light/dark pair, falling back to `Paper` for missing light themes and `Ink` for missing dark themes while still supporting any built-in or custom `.toml` theme.
- **BREAKING** (UX contract update for `theme-preferences`): While **Follow system appearance** is enabled in Preferences → Appearance, present **Light theme** and **Dark theme** slot selectors below the toggle (defaulting to the slot matching the current system appearance) and filter the swatch grid below to choose the theme for the active slot (`!is_dark` for light, `is_dark` for dark). Activating a swatch in follow-system mode updates that slot instead of disabling follow-system mode; returning to manual mode uses the Follow system appearance switch or Cycle Theme.
- Reset Preferences restores `system_light_theme = "Paper"` and `system_dark_theme = "Ink"` in addition to returning to manual Paper.
- **Non-goals**: Time-based schedules, automatic switching of the separate code-block color preference (`code_theme`), per-theme custom-color authoring UI, or OS-wide appearance controls.

## Capabilities

### New Capabilities

### Modified Capabilities

- `theme-preferences`: Extends follow-system appearance with configurable light and dark theme slots, slot-aware swatch selection in Preferences → Appearance, slot-appropriate missing-theme fallbacks, and TOML persistence/reset rules.

## Impact

The change touches `AppPreferences` in `src/model.rs`, TOML persistence in `src/storage/preferences.rs`, runtime theme state and resolution in `src/app/mod.rs`, `src/app/application.rs`, and `src/app/appearance.rs`, the Appearance tab UI in `src/app/root_view.rs`, all 8 locales in `src/i18n.rs` and `src/i18n/ko.rs`, user documentation in `docs/user-guide.md`, and unit/GPUI regression tests. Automatic and slot-driven theme updates continue to flow through the existing presentation path, preserving document versions, cached text handles, shared `Arc` derived Markdown state, and memoized syntax highlighting.
