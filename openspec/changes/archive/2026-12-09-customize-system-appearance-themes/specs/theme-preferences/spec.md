## MODIFIED Requirements

### Requirement: The Preferences panel SHALL let the user choose a theme by swatch

Preferences → Appearance SHALL render a theme swatch grid where each built-in or custom theme card shows palette colors, its name, and a check mark when selected. In manual mode, activating a card applies and persists that manual theme. In follow-system mode, activating a card updates the active light or dark slot instead of disabling follow-system mode. Cycle Theme SHALL advance from the active theme and return to manual mode. The General tab SHALL NOT host the swatch grid.

#### Scenario: Theme cards show a color preview and the active marker
- **WHEN** the Preferences panel Appearance tab is open in manual mode
- **THEN** each theme card displays a multi-segment color swatch drawn from the theme palette and shows a check mark only on the currently active theme

#### Scenario: Selecting a theme applies and persists it
- **WHEN** follow-system mode is off and the user clicks a theme card
- **THEN** that theme becomes the manual selection immediately and the preferences file records the selected theme
- **AND** the active card receives a highlighted border

#### Scenario: Selecting a theme in follow-system mode updates the selected appearance slot
- **WHEN** follow-system mode is on and the user clicks a theme card while editing the Light or Dark slot
- **THEN** follow-system mode remains on and the clicked theme is persisted to that slot
- **AND** the clicked card shows the active check mark and highlighted border for that slot
- **AND** if that slot matches the current system appearance, the active palette updates immediately

#### Scenario: Editing the inactive appearance slot saves without overriding the live palette
- **WHEN** follow-system mode is on in a light desktop session and the user switches to the Dark theme slot and clicks `Tokyo Night`
- **THEN** `Tokyo Night` is persisted as `system_dark_theme` and marked selected in the Dark slot
- **AND** the currently rendered window palette stays on the configured light theme until the desktop switches to dark

#### Scenario: Cycling themes returns to manual selection
- **WHEN** the user invokes Cycle Theme while following the system
- **THEN** the theme after the currently active theme in the existing order becomes the persisted manual selection and follow-system mode is off

#### Scenario: Custom themes appear alongside built-ins
- **WHEN** custom theme files exist in the themes directory
- **THEN** they appear in the swatch grid together with the built-in themes, with built-ins winning on name collisions
- **AND** in follow-system mode they are filtered by their `is_dark` flag into the matching Light or Dark slot

#### Scenario: General tab does not host the swatch grid
- **WHEN** the Preferences panel General tab is open
- **THEN** the theme swatch grid is not rendered in that tab

### Requirement: Theme and language choices SHALL persist in a single preferences file

Markion SHALL persist the manual theme, language, `follow_system_appearance`, `system_light_theme` (default `Paper`), and `system_dark_theme` (default `Ink`) in `config.toml`. Missing, empty, or invalid follow-system values SHALL fall back to defaults without discarding other preferences. System appearance events SHALL not rewrite `config.toml` or replace the manual theme, and unrelated saves SHALL retain it. Reset Preferences SHALL restore manual Paper and default `Paper`/`Ink` system slots.

#### Scenario: Language and theme round-trip through the preferences file
- **WHEN** preferences with a manual theme of `Forest`, language `zh`, `system_light_theme = "GitHub Light"`, and `system_dark_theme = "Tokyo Night"` are saved and reloaded
- **THEN** all values are restored exactly

#### Scenario: Older preferences files without a language line upgrade gracefully
- **WHEN** a preferences file written by an older build omits `language`, `follow_system_appearance`, `system_light_theme`, and `system_dark_theme`
- **THEN** the language defaults to English, follow-system mode is off, `system_light_theme` defaults to `Paper`, `system_dark_theme` defaults to `Ink`, and the theme is honored as before

#### Scenario: Invalid follow-system values preserve other preferences
- **WHEN** `config.toml` contains a non-boolean `follow_system_appearance` or empty/non-string `system_light_theme` / `system_dark_theme` values alongside valid preferences
- **THEN** the invalid fields fall back to `false`, `Paper`, and `Ink` respectively while all other valid preferences load intact

#### Scenario: The manual theme survives automatic switches and restart
- **WHEN** the user enables follow-system mode, customizes `system_light_theme` and `system_dark_theme`, experiences a system appearance change, saves an unrelated preference, and restarts Markion
- **THEN** the system appearance change alone does not write the preferences file
- **AND** follow-system mode and the configured light/dark slot themes persist across restart
- **AND** turning off the switch restores the manual theme saved before follow-system mode was enabled

#### Scenario: Reset preferences restores manual Paper
- **WHEN** the user confirms Reset Preferences while follow-system mode is enabled with custom light and dark slot themes
- **THEN** Paper applies in manual mode, `system_light_theme` resets to `Paper`, `system_dark_theme` resets to `Ink`, and all reset values persist across restart

### Requirement: Markion SHALL optionally follow the system appearance

Preferences → Appearance SHALL offer a localized **Follow system appearance** switch above the theme swatches. While enabled, Markion SHALL show localized **Light theme** and **Dark theme** slot selectors below the switch, filter the swatch grid by `is_dark` for the active slot, and resolve startup and live system appearance changes to the configured light or dark theme (falling back to Paper or Ink if missing). Automatic switches SHALL preserve code-block color, document state, and shared caches.

#### Scenario: Enable follow-system mode in a dark desktop session
- **WHEN** the user turns on Follow system appearance while the desktop uses dark appearance
- **THEN** the switch shows as enabled, the Dark theme slot is focused by default, and the configured dark theme (`Ink` by default) becomes active immediately

#### Scenario: Startup and live appearance changes use the matching theme
- **WHEN** the user launches Markion with follow-system mode enabled, `system_light_theme = "Solarized Light"`, and `system_dark_theme = "One Dark"` on a dark desktop
- **THEN** the app starts in `One Dark`
- **AND** subsequent dark-to-light and light-to-dark desktop changes switch between `Solarized Light` and `One Dark` while Preferences is closed
- **AND** custom `.toml` themes configured in either slot apply their palettes and `[fonts]` while preserving open documents, undo history, text handles, `code_theme`, and shared derived Markdown data

#### Scenario: Missing configured themes fall back to the matching appearance default
- **WHEN** follow-system mode is enabled and `system_light_theme` or `system_dark_theme` names a theme that is no longer available
- **THEN** a light system appearance falls back to `Paper` and a dark system appearance falls back to `Ink`
- **AND** when `config.toml` explicitly names an existing theme whose `is_dark` differs from the slot, Markion still resolves that named theme without error

#### Scenario: A desktop with no available color scheme uses Paper
- **WHEN** follow-system mode is enabled and the desktop provides no initial color scheme
- **THEN** Markion remains usable in the configured light theme (`Paper` by default) with Follow system appearance still enabled
- **AND** a dark appearance reported later switches to the configured dark theme

#### Scenario: Refreshing custom themes updates an active follow-system custom theme
- **WHEN** follow-system mode is enabled with a custom theme active and the user opens Preferences after updating or removing that theme file on disk
- **THEN** Markion reloads custom themes and re-resolves the active theme for the current system appearance

#### Scenario: Turning follow-system mode off restores the manual theme
- **WHEN** the user turns off Follow system appearance after an automatic switch
- **THEN** the last saved manual theme applies immediately, including a saved custom theme that is still available
- **AND** the Light/Dark slot selectors hide and the swatch grid returns to showing all themes for manual selection
- **AND** subsequent system appearance changes leave the manual theme active
