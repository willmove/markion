## REMOVED Requirements

### Requirement: Preferences panel SHALL expose Keep inline syntax hidden
**Reason** The old negative wording does not cover structural prefixes.
**Migration** Use Show syntax markers while editing in the same section.

### Requirement: Keep inline syntax hidden SHALL persist safely
**Reason** Older versions wrote the previous default even without an explicit choice.
**Migration** Adopt the positive setting with marker display off when the new key is absent. People who want progressive reveal can enable it explicitly.

## ADDED Requirements

### Requirement: Show syntax markers while editing
Preferences SHALL offer a localized Show syntax markers while editing switch, default off, in the existing display settings. Switching it SHALL affect the next Visual Edit frame without changing document bytes, history, dirty state, selection or versioned derivations. Source, Split and Read SHALL retain existing behavior.

#### Scenario: Choose local reveal
- **WHEN** the writer enables marker display and returns to the start of a heading
- **THEN** local prefix reveal is enabled, persists across restarts and can be disabled again

#### Scenario: Safe defaults and migration
- **WHEN** the positive setting is absent, invalid or reset, including a configuration containing only the old stable_visual_inline field
- **THEN** the switch is off and supported text stays rendered
- **AND** an explicit new boolean takes precedence over any legacy value
