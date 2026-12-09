## 1. Preferences Model and TOML Persistence

- [x] 1.1 Add `system_light_theme` (default `"Paper"`) and `system_dark_theme` (default `"Ink"`) to `AppPreferences` in `src/model.rs` and `PreferencesFile` in `src/storage/preferences.rs` with tolerant deserialization for missing, empty/whitespace, and non-string values. Verify round-trip, legacy upgrade, and malformed-value unit tests pass in `src/storage/preferences.rs` and `src/lib.rs`.

## 2. Runtime System Theme Resolution and Lifecycle

- [x] 2.1 Add appearance-matched fallback theme resolution (`resolve_theme_definition_with_fallback`, light → `Paper`, dark → `Ink`) and wire `system_light_theme` / `system_dark_theme` through `MarkionApp` startup, `current_preferences`, `on_system_appearance_changed`, `toggle_follow_system_appearance`, `set_system_theme`, `show_preferences` custom-theme reload, and `reset_preferences`. Verify GPUI tests cover built-in and custom `.toml` pairs, live switches without writing `config.toml`, inactive-slot edits preserving live palette, slot-specific missing-theme fallbacks, cross-polarity config values, font refresh with intact document/cache invariants, and reset.

## 3. Appearance Tab Slot UI, Localization, and Docs

- [x] 3.1 Add localized Light/Dark system theme slot labels across all 8 locales in `src/i18n.rs` and `src/i18n/ko.rs`, and render the Plan B slot selector + `is_dark`-filtered swatch grid in `preferences_appearance_body` (`src/app/root_view.rs`) when `follow_system_appearance` is enabled. Verify i18n completeness tests and GPUI UI interaction tests cover default slot focus matching window appearance, switching slots, filtering by `is_dark`, selecting swatches without disabling follow-system mode, and returning to manual mode via the toggle and `CycleTheme`.
- [x] 3.2 Update `docs/user-guide.md` (English and Simplified Chinese) to describe customizable light/dark themes in follow-system mode and the `system_light_theme` / `system_dark_theme` keys. Verify documented keys and labels match the implementation.

## 4. Integration and Native Verification

- [x] 4.1 Run `cargo test --workspace` and verify the live Markion binary on the native Linux desktop session (isolated `XDG_CONFIG_HOME`): verify Preferences → Appearance slot selector rendering, choosing custom light/dark theme pairs, persistence to `config.toml`, restart restoration, and live system appearance switching / portal behavior. Record verification evidence.

## Acceptance record

Checks completed on 2026-12-09.

| Check | Result | Evidence |
| --- | --- | --- |
| Workspace tests (`LC_ALL=C cargo test --workspace`) | Pass | `cargo fmt --check` clean; 2,543 passed, 0 failed, 5 ignored across all workspace crates (including preferences TOML round-trip/malformed-value tests, all 8 locales i18n completeness tests, and 4 `follow_system_appearance` GPUI unit/UI tests plus `reset_preferences`). |
| Linux X11 live UI (DDE desktop portal `color-scheme = 2`) | Pass | Verified startup directly in configured `Solarized Light` (`#fdf6e3`), visual inspection of Plan B Light/Dark slot buttons and `is_dark`-filtered swatch grids (including custom `.toml` themes `Cream` and `Midnight Nebula`), clicking `Cream` applies immediately while preserving `follow_system_appearance = true` and manual `Forest`, clicking Dark slot + `Midnight Nebula` persists `system_dark_theme` without altering live light palette, and turning off the switch restores manual `Forest` and the full grid. |
| Linux X11 live XDG Desktop Portal switching (isolated `dbus-run-session`) | Pass | Verified Dark startup (`color-scheme = 1`) renders custom `Midnight Nebula` (`#171422`), live `SettingChanged` (`1 -> 2 -> 1`) switches between `Cream` (`#fffaf0`) and `Midnight Nebula` (`#171422`) without modifying `config.toml` content or mtime, and missing configured themes fall back to `Ink` (`#0f172a`) in dark mode and `Paper` (`#ffffff`) in light mode. |

## Workflow follow-up

- Validate the change (`openspec validate customize-system-appearance-themes --strict`), archive it to sync `openspec/specs/theme-preferences/spec.md`, re-run `cargo test --workspace`, and create the git commit.
