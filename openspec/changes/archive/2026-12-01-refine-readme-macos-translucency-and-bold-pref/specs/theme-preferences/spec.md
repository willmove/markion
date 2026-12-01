## ADDED Requirements

### Requirement: General Preferences SHALL expose a concise default-on punctuation-adjacent bold toggle
General Preferences SHALL label the `punctuation_adjacent_bold` toggle with concise, plain-language localized wording in every supported interface language (for example, `粗体含标点无需空格` in Simplified Chinese and `Bold with punctuation (no space)` in English). The `punctuation_adjacent_bold` preference SHALL default to enabled (`true`) when omitted from `config.toml`, when an invalid value is encountered, or when preferences are reset, while preserving explicit saved `true`/`false` choices.

#### Scenario: Missing, invalid, or reset preferences default punctuation-adjacent bold to enabled
- **WHEN** Markion loads a configuration omitting `punctuation_adjacent_bold`, containing an invalid value for it, or after the user resets preferences
- **THEN** `punctuation_adjacent_bold` is enabled (`true`) and open documents render punctuation-adjacent closing bold syntax as strong emphasis

#### Scenario: User can toggle and persist the preference with concise localized wording
- **WHEN** the user opens Preferences → General in any supported interface language and switches the toggle off or on
- **THEN** the concise localized label is displayed, open and new documents update immediately without altering source bytes or undo history, and the explicit boolean choice persists across restarts
