## Context

In `2026-12-05-follow-system-appearance`, Markion separated persisted manual theme selection (`manual_theme`, `manual_custom_theme`) from the effective runtime palette (`selected_theme_name`, `theme_palette`) and added `follow_system_appearance`. However, `MarkionApp::system_theme_name` hardcoded `Paper` for light appearances and `Ink` for dark appearances, and `resolve_theme_definition` always fell back to `Paper`. See `proposal.md` for user motivation.

## Goals / Non-Goals

**Goals:**
- Let users choose any built-in or custom `.toml` theme for each system appearance slot (`system_light_theme`, `system_dark_theme`) while keeping `Paper` and `Ink` as defaults.
- Provide an intuitive slot-based swatch picker in Preferences → Appearance when follow-system mode is enabled, avoiding duplicate theme lists and accidental manual exits.
- Preserve existing document/cache invariants, `code_theme` independence, and backward-compatible `config.toml` loading.

**Non-Goals:**
- Changing manual theme persistence (`theme` / `custom_theme`) or built-in catalog ordering (`Paper`, `Ink`, `Solar`, `Forest`, `Rose`, `Graphite`, ...).
- Adding time-based appearance schedules or coupling `code_theme` to system appearance.

## Decisions

1. **Store single-string `system_light_theme` and `system_dark_theme` keys in `config.toml`.**
   - Unlike the legacy manual selection split (`theme` + `custom_theme`), `resolve_theme_definition_with_fallback` resolves built-ins first (case-insensitively) and then `custom_themes`. A single name per slot supports both built-ins and custom `.toml` themes cleanly without introducing redundant `custom_system_*` keys.
   - Missing, empty/whitespace-only, or non-string values deserialize to `"Paper"` / `"Ink"` via tolerant `toml::Value` deserializers.
   - *Alternative considered*: nested `[system_appearance]` table. Rejected to stay consistent with the existing top-level `follow_system_appearance`, `theme`, and `custom_theme` keys.

2. **Resolve system themes with appearance-matched fallbacks (`Paper` for light, `Ink` for dark).**
   - Introduce `resolve_theme_definition_with_fallback(name, custom_themes, fallback_name)` so an unavailable custom dark theme degrades to `Ink` rather than flashing light `Paper`.
   - Do not reject cross-polarity names at config resolution time: if a user edits `config.toml` directly to name an existing theme regardless of `is_dark`, it still resolves.
   - Re-resolve the active system theme inside `show_preferences` after reloading `self.custom_themes` so edited/deleted custom themes take effect even when `follow_system_appearance` is enabled.

3. **Reuse the Appearance swatch grid for slot editing in follow-system mode (Plan B).**
   - Track a transient UI field `system_theme_slot: SystemAppearanceSlot` (`Light` | `Dark`, not persisted).
   - Sync `system_theme_slot` to match `window.appearance()` whenever the user enables follow-system mode or opens Preferences while follow-system mode is active.
   - When `follow_system_appearance` is on:
     - Render two slot selector buttons (**Light theme** and **Dark theme**) directly under the toggle, each showing a compact palette swatch preview and the resolved theme name for that slot.
     - Filter the swatch grid below by `theme.is_dark == (slot == Dark)` and highlight the theme currently configured for that slot.
     - Clicking a swatch calls `set_system_theme(slot, &theme_name, window.appearance(), cx)`, persisting the slot without turning off `follow_system_appearance`, and immediately applying the palette when `slot` matches `window.appearance()`.
   - When `follow_system_appearance` is off: hide the slot selectors and render the full swatch grid wired to `apply_theme_by_name` exactly as before. `CycleTheme` still exits follow-system mode to manual selection.
   - *Alternative considered*: two inline dropdown rows above the existing manual swatch grid (like font pickers). Rejected because showing two separate theme selection surfaces on the same screen adds clutter and makes accidental clicks on the manual grid exit follow-system mode.

```text
config.toml
  ├── manual: theme + custom_theme
  └── follow_system_appearance + system_light_theme + system_dark_theme
                                              │
GPUI window appearance (Light / Dark) ────────┼──► resolve_theme_definition_with_fallback
                                              │       (Light -> Paper, Dark -> Ink)
                                              ▼
                              apply_effective_theme
                                ├── theme_palette & active_theme_definition()
                                │     ├── UI chrome & preview colors
                                │     ├── diagram is_dark & editor data-file palette
                                │     └── theme [fonts] -> refresh typography only if changed
                                └── untouched: document version, text handle,
                                    Arc preview/outline/stats, syntax highlight memo, code_theme
```

## Risks / Trade-offs

- **Changed swatch behavior while follow-system is enabled** → Document clearly in `theme-preferences` spec and `docs/user-guide.md`; update `follow_system_appearance_switch_and_manual_overrides` to verify both slot editing and returning to manual mode via the switch and `CycleTheme`.
- **Hand-authored custom dark theme missing `is_dark = true`** → Because `ThemeFile::is_dark` defaults to `false`, such a theme appears under the Light slot in the UI until `is_dark = true` is set (which is already required for Mermaid diagrams and data-file token colors). Config resolution itself does not restrict `is_dark`, so direct config edits still work.
- **Linux desktop portal availability for native verification** → Verify both isolated live UI interactions and XDG Desktop Portal / live window appearance behavior on the active Linux X11 desktop session, and explicitly record what was exercised natively vs. in GPUI tests.

## Migration Plan

Existing `config.toml` files without `system_light_theme` or `system_dark_theme` automatically load `"Paper"` and `"Ink"`, preserving existing v0.7.3 behavior with zero migration steps.
