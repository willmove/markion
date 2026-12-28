## ADDED Requirements

### Requirement: Visual Edit fence language choices
The editable fence header in Visual Edit SHALL provide a scrollable language menu alongside direct editing of the language token. The menu SHALL include plain text, common supported code identifiers and Mermaid. Read and Split Preview SHALL keep their non-editable labels. Only a committed change to the first language token may modify the document.

#### Scenario: Choose a language
- **WHEN** the author chooses a language on a bare or labelled fence
- **THEN** the editor inserts or replaces only the first info token, preserving delimiters, spacing, extra options and payload
- **AND** the block renders according to the chosen token and a single Undo restores the original source

#### Scenario: Type a custom language
- **WHEN** the author clicks the language text or empty placeholder and types a custom identifier
- **THEN** direct token editing remains available even for an identifier absent from the list
- **AND** whitespace, backticks and line breaks cannot be inserted through that field

#### Scenario: Dismiss or invalidate the menu
- **WHEN** the author presses Escape, clicks away, changes views, switches documents or edits the original document before choosing
- **THEN** the menu cannot apply an edit to the outdated target
- **AND** opening, scrolling or dismissing the menu alone leaves source, history and document version unchanged
