## ADDED Requirements

### Requirement: Update dialogs follow the active theme
Markion SHALL display update results, available and ready updates, failures, and installation notices in an in-window dialog that uses the active theme. The dialog SHALL lay out localized text and actions within the viewport, wrap details, and provide scrolling when details exceed the available height. The dialog SHALL accept keyboard and pointer input, restore the previous focus on dismissal, and treat Escape as OK for informational notices and Later when the latter is offered. An update dialog SHALL wait for a visible in-window confirmation to close before taking its place.

#### Scenario: Update results follow the selected theme
- **WHEN** Markion shows an up-to-date or update-ready dialog with a light or dark theme selected
- **THEN** the panel, text, border, and controls use the selected theme
- **AND** the localized details and actions fit inside the dialog

#### Scenario: Long update details remain readable
- **WHEN** localized update details or error text exceed the available width or height
- **THEN** users can read the entire detail by wrapping and scrolling
- **AND** the action buttons remain available

#### Scenario: The user dismisses a ready update
- **WHEN** the user dismisses the ready dialog with Escape or Later
- **THEN** Markion restores the previous focus and keeps the verified package staged

#### Scenario: An update becomes ready during an unsaved-changes confirmation
- **WHEN** the updater tries to present a result while an unsaved-changes confirmation is visible
- **THEN** the confirmation keeps its focus and accepts the user's answer
- **AND** the updater presents its dialog after the confirmation closes if the window is still open
