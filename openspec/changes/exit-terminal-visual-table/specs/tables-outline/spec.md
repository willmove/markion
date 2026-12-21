## ADDED Requirements

### Requirement: Enter continues writing after a terminal Visual Edit table

In Visual Edit, Enter in the final cell of an editable GFM table with no following visual row SHALL create and focus an editable blank paragraph below the complete table as one undoable edit. The table's authored bytes and line-ending style SHALL be preserved, and the paragraph SHALL be separated so that writing into it does not append another GFM table row. Ordinary Enter traversal with a next cell or block, Tab row creation, Shift+Enter cell breaks, and vertical arrow navigation SHALL retain their existing behavior.

#### Scenario: Resume writing below the only table

- **WHEN** the user presses Enter in the last cell of the only GFM table in a new Visual Edit document, with no following visual row
- **THEN** the caret moves to a blank paragraph outside the table
- **AND** text typed there parses as a separate paragraph without changing any table row
- **AND** undoing the paragraph insertion restores the original source and selection

#### Scenario: Existing content is not rewritten

- **WHEN** a following visual row already exists, or another table cell is available for Enter traversal
- **THEN** Enter follows the existing traversal without inserting a new paragraph

#### Scenario: Write below a table with existing line endings

- **WHEN** the last cell hands off to whitespace containing a trailing line ending, blank lines or a gap before other content
- **THEN** typing or pasting there SHALL produce visible text outside the table while preserving table bytes and subsequent blocks
- **AND** missing separation SHALL use the document line endings and undo together with the input
- **AND** cancelling input composition SHALL leave no tentative text or separators

#### Scenario: Move up before writing

- **WHEN** the user inserts a table in a blank document, presses Enter in its last cell, presses Up and types into the preceding blank line
- **THEN** Up alone SHALL preserve the document and history
- **AND** the text SHALL appear as a paragraph outside the original table, including after reopening
