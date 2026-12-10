## ADDED Requirements

### Requirement: General Preferences control external reuse and document tab targeting
General Preferences SHALL expose localized Single-instance behavior and Open documents in current tab toggles. For absent or invalid values, Single-instance behavior SHALL default to on and Open documents in current tab SHALL default to off. Both preferences SHALL persist explicit choices and participate in preference reset. Changes SHALL apply to subsequent opens without restarting the editor.

#### Scenario: Upgrade with an explicit preference
- **WHEN** an existing configuration contains a valid open_in_current_tab or single_instance value
- **THEN** Markion uses the saved value

#### Scenario: Missing settings and reset
- **WHEN** preferences are reset or the configuration has no valid values for the two settings
- **THEN** new documents use new tabs by default and external opens reuse an available Markion window
