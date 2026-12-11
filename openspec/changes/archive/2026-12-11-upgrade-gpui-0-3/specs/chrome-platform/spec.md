## ADDED Requirements

### Requirement: Accessible mode and document tab controls
Visible view-mode and document-tab controls SHALL expose their names and active state to desktop assistive technology. Names for application commands SHALL follow the current interface language. Assistive activation SHALL use the same handlers as pointer activation, including the unsaved-changes guard when closing a document.

#### Scenario: Discover and choose a view mode
- **WHEN** an assistive client inspects the Compact or Standard view-mode controls
- **THEN** it receives localized names and the active state for the visible controls
- **AND** activating a control selects the same view mode as a pointer click

#### Scenario: Discover and switch document tabs
- **WHEN** an assistive client inspects a window with multiple tabs
- **THEN** it receives the displayed tab names and can identify the selected tab
- **AND** activating a tab or its close control follows the corresponding pointer behavior
