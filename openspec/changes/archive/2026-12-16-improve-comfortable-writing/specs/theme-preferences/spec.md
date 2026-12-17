## ADDED Requirements

### Requirement: Localized Preferences search
Preferences SHALL expose cross-tab search using localized names and setting keywords. Results SHALL identify the destination, support keyboard navigation and activation, and distinguish focus, hover, empty and disabled states using the active palette. Query input SHALL remain separate from document input.

#### Scenario: Find a control
- **WHEN** the user searches for reading size or sync, selects a result with arrow keys and presses Enter
- **THEN** the relevant tab opens and the matching setting or section is identifiable

#### Scenario: Clear an empty search
- **WHEN** an unmatched query is cleared with Escape
- **THEN** Preferences stays open, the tab content returns and no document edits occur
