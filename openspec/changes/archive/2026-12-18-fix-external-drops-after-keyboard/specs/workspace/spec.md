## ADDED Requirements

### Requirement: Native drops after keyboard input
The workspace SHALL accept supported external file drops on a document pane after keyboard input without requiring an intervening mouse move inside the window. Target selection and document ordering SHALL follow the same rules as a drop after pointer input.

#### Scenario: Drag after a keystroke
- **WHEN** the last window input was a key press and a user drags a JSON file from outside the window onto the document pane
- **THEN** the editor opens the dropped JSON as a source document without modifying the current document

#### Scenario: Cancel a drag
- **WHEN** a file drag enters and leaves the window without submission
- **THEN** the editor opens no files
