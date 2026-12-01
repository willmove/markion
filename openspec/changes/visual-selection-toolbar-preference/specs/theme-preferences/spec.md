## ADDED Requirements

### Requirement: Preferences SHALL expose the selection formatting toolbar
General Preferences SHALL provide a localized global toggle for the Visual Edit selection formatting toolbar. The toggle SHALL apply immediately and persist in `config.toml` as the boolean `selection_toolbar_enabled`. The default, a missing or invalid value, and Reset Preferences SHALL all set the toggle to off. An invalid value SHALL preserve other valid preferences.

#### Scenario: Opt in and restore the setting
- **WHEN** the user enables the selection formatting toolbar in General Preferences
- **THEN** the setting applies immediately and reopens as enabled after an application restart

#### Scenario: Start or reset with the toolbar off
- **WHEN** the preference is missing, invalid, or reset
- **THEN** the selection formatting toolbar is off
