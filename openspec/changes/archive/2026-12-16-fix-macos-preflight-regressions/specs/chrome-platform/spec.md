## ADDED Requirements

### Requirement: macOS native file panels own editing shortcuts
While a native file panel has keyboard focus its editing commands SHALL stay with the panel and leave the underlying document untouched.

#### Scenario: Paste into Go to Folder
- **WHEN** the user pastes in Go to Folder during Word import and cancels
- **THEN** the field receives the text and the editor and saved file remain unchanged even with silent autosave enabled

### Requirement: Find feedback belongs to the active document
Search counts shown in the status bar SHALL refer to the active document and search domain.

#### Scenario: Switch to an unmatched document
- **WHEN** Find is open with three matches and the user switches to a document with none
- **THEN** neither the Find panel nor the status bar shows the old count
