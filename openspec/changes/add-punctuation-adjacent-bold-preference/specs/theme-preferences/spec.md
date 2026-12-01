## ADDED Requirements

### Requirement: General Preferences SHALL expose punctuation-adjacent bold

General Preferences SHALL display a localized toggle for punctuation-adjacent bold. The preference SHALL be stored as the boolean `punctuation_adjacent_bold` in `config.toml`. It SHALL default to off when missing, invalid, or reset.

#### Scenario: The toggle applies to open and future documents
- **WHEN** the user changes the toggle
- **THEN** the new value is saved and used on the next rendered frame and when opening additional documents
- **AND** changing the preference preserves source bytes, the dirty flag, and undo history

#### Scenario: The preference restores on restart
- **WHEN** the user restarts after setting the preference
- **THEN** the toggle and rendered document modes reflect the saved value
