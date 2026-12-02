## ADDED Requirements

### Requirement: A double-click in the empty trailing area opens a blank tab

In Compact and Standard layouts, a left-button double-click in the empty space between the last visible document tab and the pinned new-tab controls SHALL open and select exactly one new untitled, empty Markdown document, using the same behavior as File → New Tab.

#### Scenario: Double-clicking the empty trailing area creates a document
- **WHEN** the document tab strip has trailing space and the user double-clicks it with the left mouse button
- **THEN** a new untitled, empty Markdown document is appended and selected
- **AND** the previous documents remain open with their contents intact

#### Scenario: Other clicks keep their own behavior
- **WHEN** the user single-clicks the trailing space, double-clicks it with another mouse button, or double-clicks an existing tab
- **THEN** the empty-space gesture does not open a new document
