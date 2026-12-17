## ADDED Requirements

### Requirement: Local keyboard selection of navigation scopes
Quick Open SHALL provide visible keyboard equivalents for choosing files, commands or headings while keeping the active query and text input focus.

#### Scenario: Search in another scope
- **WHEN** the focused picker receives a scope shortcut
- **THEN** it selects the indicated scope with the search term preserved and leaves document content and selection untouched

#### Scenario: Protect composition
- **WHEN** an input method has marked text in Quick Open
- **THEN** scope selection cannot replace the marked text or switch documents
