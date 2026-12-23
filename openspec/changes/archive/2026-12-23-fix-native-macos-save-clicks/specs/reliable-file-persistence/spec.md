## ADDED Requirements

### Requirement: Native macOS Save As accepts pointer input after recent folder selection
The macOS Save As panel SHALL let users choose a recent folder and complete or cancel the operation by mouse in the same native panel. Returning to the panel after switching applications SHALL preserve this behavior. Existing files SHALL still require native replacement confirmation.

#### Scenario: Click Save after a pause
- **WHEN** the user chooses a writable recent folder in the location menu, leaves the panel open, then clicks Save once with a new valid filename
- **THEN** the panel closes and the document is saved in that folder with the expected contents
- **AND** the active document and session point to the selected path

#### Scenario: Click Cancel after returning to the application
- **WHEN** the user selects a recent folder, switches away and back, then clicks Cancel
- **THEN** the panel closes, the original document remains active and no destination is created

#### Scenario: Existing destination
- **WHEN** the selected name already exists in the chosen folder and the user clicks Save
- **THEN** the user can decline replacement and the existing file remains unchanged
