## ADDED Requirements

### Requirement: Current document in the file tree
The Files list SHALL indicate the visible row for the current document independently of hover, and preserve explicit file operations, keyboard selection and bounded virtualization.

#### Scenario: Open outside the tree
- **WHEN** the writer opens a file by another route and reveals its folder in Files
- **THEN** the row for that file is visually distinguished without changing the file selection or scrolling to another row
