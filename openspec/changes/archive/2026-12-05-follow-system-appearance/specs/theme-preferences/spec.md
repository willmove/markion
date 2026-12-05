## ADDED Requirements

### Requirement: Markion SHALL optionally follow the system appearance

Preferences → Appearance SHALL offer a localized **Follow system appearance** switch above the theme swatches. Enabling it SHALL immediately apply Paper for a light system appearance and Ink for a dark system appearance. While enabled, Markion SHALL resolve the theme at startup and apply subsequent system appearance changes without a restart, including when Preferences is closed. When the desktop reports no color-scheme preference or cannot provide an initial color scheme, Paper SHALL be used until a different appearance is reported. Automatic changes SHALL affect the same surfaces as manually selecting the corresponding theme and SHALL preserve the separate code-block color preference, document source, version, dirty state, selection, undo/redo history, and shared version-cached Markdown data.

#### Scenario: Enable follow-system mode in a dark desktop session
- **WHEN** the user turns on Follow system appearance while the desktop uses dark appearance
- **THEN** the switch shows as enabled and Ink becomes the active theme immediately

#### Scenario: Startup and live appearance changes use the matching theme
- **WHEN** the user launches Markion with follow-system mode enabled on a desktop using dark appearance
- **THEN** the app uses Ink when the desktop appearance is available
- **AND** subsequent dark-to-light and light-to-dark desktop changes switch the active theme between Paper and Ink while Preferences is closed
- **AND** the open documents and their shared derived Markdown data retain their current state

#### Scenario: A desktop with no available color scheme uses Paper
- **WHEN** follow-system mode is enabled and the desktop provides no initial color scheme
- **THEN** Markion remains usable in Paper with Follow system appearance still enabled
- **AND** a dark appearance reported later switches the active theme to Ink

#### Scenario: Turning follow-system mode off restores the manual theme
- **WHEN** the user turns off Follow system appearance after an automatic switch
- **THEN** the last saved manual theme applies immediately, including a saved custom theme that is still available
- **AND** subsequent system appearance changes leave the manual theme active

## MODIFIED Requirements

### Requirement: The Preferences panel SHALL let the user choose a theme by swatch

The system SHALL render an Appearance tab in the Preferences panel containing a swatch grid where each theme (built-in plus any custom theme) is a card showing a preview of representative palette colors, the theme name, and a check mark on the active theme. Activating a card or invoking Cycle Theme SHALL turn off follow-system mode and immediately apply and persist the chosen theme. Cycle Theme SHALL continue from the currently active theme in the existing catalog order. The General tab SHALL NOT contain the swatch grid.

#### Scenario: Theme cards show a color preview and the active marker
- **WHEN** the Preferences panel Appearance tab is open in either mode
- **THEN** each theme card displays a multi-segment color swatch drawn from the theme palette and shows a check mark only on the currently active theme

#### Scenario: Selecting a theme applies and persists it
- **WHEN** the user clicks a theme card, including the currently active card while following the system
- **THEN** that theme becomes the manual selection immediately, follow-system mode is off, and the preferences file records the selected theme and mode
- **AND** the active card receives a highlighted border

#### Scenario: Cycling themes returns to manual selection
- **WHEN** the user invokes Cycle Theme while following the system
- **THEN** the theme after the currently active theme in the existing order becomes the persisted manual selection and follow-system mode is off

#### Scenario: Custom themes appear alongside built-ins
- **WHEN** custom theme files exist in the themes directory
- **THEN** they appear in the swatch grid together with the built-in themes, with built-ins winning on name collisions

#### Scenario: General tab does not host the swatch grid
- **WHEN** the Preferences panel General tab is open
- **THEN** the theme swatch grid is not rendered in that tab

### Requirement: Theme and language choices SHALL persist in a single preferences file

Markion SHALL store the manual theme, selected interface language, and the boolean `follow_system_appearance` in `config.toml`. The existing `theme`, `custom_theme`, and `language` keys and their current defaults and fallback rules SHALL continue to apply. Missing or non-boolean `follow_system_appearance` values SHALL default to false without discarding other valid preferences. A system appearance change SHALL neither rewrite `config.toml` nor replace the stored manual theme. Any later preference save while following the system SHALL still retain the manual choice. Reset Preferences SHALL set follow-system mode to false and restore Paper as the manual theme.

#### Scenario: Language and theme round-trip through the preferences file
- **WHEN** preferences with a manual theme of `Forest` and a language of `zh` are saved and reloaded
- **THEN** both values are restored exactly

#### Scenario: Older preferences files without a language line upgrade gracefully
- **WHEN** a preferences file written by an older build omits `language` and `follow_system_appearance`
- **THEN** the language defaults to English, follow-system mode is off, and the theme is honored as before

#### Scenario: Invalid follow-system values preserve other preferences
- **WHEN** `config.toml` contains a non-boolean `follow_system_appearance` value alongside valid preferences
- **THEN** Markion loads in manual mode with those valid preferences

#### Scenario: The manual theme survives automatic switches and restart
- **WHEN** the user enables follow-system mode, changes the system appearance, saves an unrelated preference, and restarts Markion
- **THEN** the system appearance change alone does not write the preferences file
- **AND** follow-system mode is still enabled and uses the current system appearance after restart
- **AND** turning off the switch restores the manual theme saved before follow-system mode was enabled

#### Scenario: Reset preferences restores manual Paper
- **WHEN** the user confirms Reset Preferences while follow-system mode is enabled
- **THEN** Paper applies in manual mode and that mode and theme persist across restart
