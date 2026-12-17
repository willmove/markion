## ADDED Requirements

### Requirement: Native sheet clipboard ownership
While a macOS file panel text field owns input, ordinary clipboard commands SHALL target the native field and SHALL NOT edit the underlying Markdown document.

#### Scenario: Paste in Go to Folder
- **WHEN** the user pastes into Go to Folder from Word import and waits beyond the autosave delay
- **THEN** the original tab stays clean and its file bytes remain unchanged

### Requirement: Pointer endpoints preserve CRLF
In Source, Split source and Visual Edit a pointer endpoint at the trailing edge of a line SHALL fall before the complete CRLF sequence.

#### Scenario: Insert at the right of a short line
- **WHEN** the user clicks to the right of A in A CRLF B CRLF and types x
- **THEN** saving yields Ax CRLF B CRLF and undo restores the original source
