## ADDED Requirements

### Requirement: Aligned Visual Edit cell insertion follows the painted text

Visual Edit SHALL place the caret at the nearest insertion boundary on the clicked text line of an editable GFM cell. Text selection, marked text, keyboard and pointer placement SHALL use the painted line's alignment for left, center and right columns, including wrapped text. Moving the caret alone SHALL leave Markdown, undo history and versioned caches unchanged.

#### Scenario: Right-aligned Chinese text
- **WHEN** a user clicks between 后 and 一 in a right-aligned cell containing 最后一格 and types 8
- **THEN** the cell contains 最后8一格 and one Undo restores the original source

#### Scenario: Keyboard and selection geometry
- **WHEN** a user moves the caret or extends a selection on a short continuation line in a centered cell
- **THEN** the caret and highlighted range coincide with the corresponding glyph boundaries on that line

#### Scenario: End padding
- **WHEN** a user clicks just beyond the final glyph at the trailing edge of a right-aligned cell, away from structural controls
- **THEN** typing appends to that cell and leaves the table separators intact
