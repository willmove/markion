## ADDED Requirements

### Requirement: GFM table headers stay visible during scrolling

Visual Edit, Split Preview, and Read SHALL keep the header of a rendered GFM table at the top of its scrolling pane once the header reaches that edge. The header SHALL stay within its own table, retain the grid's column alignment and formatting, and leave room to read body content. A header too tall to leave usable body space SHALL scroll normally. Pinning SHALL preserve the table's layout height, document text, version, dirty state, selection, history, and cached Markdown.

#### Scenario: Scroll down and back through a table

- **WHEN** the user scrolls a table with body rows past the top of the rendered pane
- **THEN** one header stays aligned with the scrolling columns at the pane's top edge
- **AND** scrolling back restores the header to its original position without moving other content

#### Scenario: Leave the table

- **WHEN** the table's bottom edge passes the pinned header
- **THEN** the header moves out with the table and never overlaps following content or another table

#### Scenario: Select header text in a preview

- **WHEN** the user selects text in the pinned header in Read or Split Preview
- **THEN** the selection belongs to the header and the table remains read-only

#### Scenario: Edit a pinned label

- **WHEN** the user clicks an editable pinned header cell in Visual Edit
- **THEN** the caret and subsequent edits target that header cell
- **AND** typing in the visible header keeps the current scroll position when row heights stay the same
- **AND** navigating to a body cell reveals its caret below the header
