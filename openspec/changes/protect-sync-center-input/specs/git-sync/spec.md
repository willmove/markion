## ADDED Requirements

### Requirement: Backup and Sync protects the covered document
While the Backup and Sync center or its setup overlay covers the editor, the app SHALL prevent typing, composition, and editor actions from changing the covered document. Active Git fields SHALL remain editable. Closing the center or explicitly restoring a reviewed version SHALL return control to the document.

#### Scenario: Typing when history has no active text field
- **WHEN** a user types or starts IME composition with the history center open
- **THEN** the underlying note, its selection, and undo history remain unchanged

#### Scenario: Returning to the editor
- **WHEN** the user dismisses the center with Escape or Close
- **THEN** document editing works again and the center no longer owns input
