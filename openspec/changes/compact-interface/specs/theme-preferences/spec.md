## MODIFIED Requirements

### Requirement: Preferences panel SHALL expose Heading menu depth
The Preferences panel SHALL include a Heading menu depth control in its non-theme display settings with two choices: **H1–H5** (default) and **H1–H6**. Activating a choice SHALL apply the setting immediately, update Paragraph menu contents, reinstall native menus, and persist the preference.

#### Scenario: Control appears in Preferences panel
- **WHEN** the Preferences panel is open
- **THEN** it shows the Heading menu depth control with the current choice highlighted

#### Scenario: Selecting H1–H6 applies immediately
- **WHEN** the user selects H1–H6
- **THEN** the Paragraph menu includes H4–H6 on the next render and native menus are reinstalled

#### Scenario: Selecting H1–H5 applies immediately
- **WHEN** the user selects H1–H5 after using H1–H6
- **THEN** H6 disappears from the Paragraph menu on the next render while H4 and H5 remain visible, and native menus are reinstalled

#### Scenario: Choice persists
- **WHEN** the user selects H1–H6 and restarts the editor
- **THEN** Heading menu depth remains H1–H6

## ADDED Requirements

### Requirement: Preferences expose a persistent Compact interface option
Preferences SHALL provide a Compact interface control in General. The setting SHALL apply immediately, persist across launches, and default to Compact when absent. Resetting preferences SHALL restore Compact layout. An explicitly saved Standard choice SHALL persist.

#### Scenario: Compact mode persists
- **WHEN** the user enables Compact interface in General and restarts Markion
- **THEN** the shared Compact row is active on startup

#### Scenario: Standard layout returns immediately
- **WHEN** the user disables Compact interface
- **THEN** the Standard in-window menu row is restored and the choice is persisted

#### Scenario: Fresh and reset preferences use Compact mode
- **WHEN** the application has no saved layout choice or preferences are reset
- **THEN** Compact mode is selected

### Requirement: Compact mode has a separate translucency preference
General preferences SHALL expose an immediately applied, persisted translucency toggle while Compact mode is selected. The option SHALL default to enabled for existing configurations. Standard mode SHALL use its solid theme surfaces.

#### Scenario: Compare Compact chrome with and without a backdrop
- **WHEN** the user switches off Compact translucency in General preferences
- **THEN** the toolbar, side panes, and status bar return to solid theme backgrounds immediately
- **AND** the choice persists across restarts
