## 1. Theme selection and persistence

- [x] 1.1 Add the default-off `follow_system_appearance` boolean to the preferences model and TOML save/load path. Verify the setting round-trips, missing and non-boolean values preserve valid settings, and older built-in and custom theme choices still load.
- [x] 1.2 Keep the saved manual choice independent from the active palette and reuse the theme application path for both. Verify that an automatic switch leaves the config file untouched, an unrelated save retains the original manual choice, and the existing font refresh preserves document selection, dirty state, undo history, text handle, and shared derived Markdown data.

## 2. Startup and controls

- [x] 2.1 Resolve the system palette during window startup and retain one GPUI appearance subscription. Verify all four appearance variants, late initial reports, repeated notifications, and manual-mode immunity through the app's theme-resolution path.
- [x] 2.2 Add the localized switch above the swatches and wire the switch, swatches, Cycle Theme, and Reset Preferences to the existing action paths. Verify the active marker, same-swatch manual override, existing cycle order, manual custom-theme restoration after restart, all supported locales, and reset to manual Paper.

## 3. Documentation and integration checks

- [x] 3.1 Update the bilingual theme settings guide with the opt-in control, Paper/Ink mapping, and return to manual selection. Verify the documented control label and configuration key match the implementation.
- [ ] 3.2 Run `cargo test --workspace` and verify light and dark startup, live switching in both directions, and manual override on native Windows, macOS, and Linux Wayland/X11 with a compatible desktop portal. Verify the Paper fallback with no Linux portal preference and record the result for each environment exercised.

## Acceptance record

Checks completed on 2026-12-05. The maintainer approved archiving with native macOS and Linux coverage still unverified. Task 3.2 remains open for that coverage.

| Check | Result | Evidence or remaining coverage |
| --- | --- | --- |
| Windows workspace tests | Pass | `cargo test --workspace --locked` reported 2,503 passed, 0 failed, and 5 ignored. GPUI regression tests covered the simulated light fallback and a later dark report, preference persistence, manual overrides, and preservation of editing state and derived caches. |
| Windows 11 build 26300 native | Pass | Paper and Ink startup, live switching in both directions, config content and modification-time preservation, and manual Solar after Cycle Theme, a subsequent system change, and restart. The probe changed the Windows app color preference, sent `WM_SETTINGCHANGE` to the isolated Markion test window, sampled its rendered background, and restored the original OS setting. |
| macOS native | Unverified | No macOS desktop session was available. Native startup, live switching in both directions, and manual override remain to be checked. |
| Linux Wayland and X11 native | Unverified | Both registered WSL distributions failed to start because their virtual disk files were missing. Native startup, portal notifications, manual override, and the Paper fallback without a desktop color-scheme preference remain to be checked. |
