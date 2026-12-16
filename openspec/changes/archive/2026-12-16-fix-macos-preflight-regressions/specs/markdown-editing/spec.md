## ADDED Requirements

### Requirement: Word clipboard emphasis respects standard font weight
Rich paste SHALL preserve bold tags when only the bidirectional weight is normal. Explicit CSS font-weight SHALL take priority.

#### Scenario: Word copies a bold Latin run
- **WHEN** a user pastes Word HTML containing a bold tag with mso-bidi-font-weight normal
- **THEN** the inserted Markdown retains strong emphasis and a single undo restores the previous text

### Requirement: Pointer edits preserve CRLF boundaries
Source and Visual Edit SHALL place end-of-line pointer hits before both bytes of a CRLF.

#### Scenario: Click beyond visible text
- **WHEN** the user clicks after A in a line ending with CRLF and types x
- **THEN** the saved line contains Ax followed by the intact CRLF
