## ADDED Requirements

### Requirement: Initial save location and native text input
Save As SHALL suggest the containing folder for a named document, the current workspace for an untitled note, and a user folder when no suitable location exists. Native macOS file fields SHALL accept editing and navigation commands without modifying the underlying document.

#### Scenario: First save from a desktop launch
- **WHEN** the process starts at the volume root and the user creates a note in an open workspace
- **THEN** the picker starts in that workspace with the suggested Markdown filename

#### Scenario: Editing in a save panel
- **WHEN** a user pastes a Unicode filename or navigates to another folder
- **THEN** the focused native field receives the input and the document retains its text
- **AND** Save confirms the destination while Cancel or Escape returns to the document without saving
