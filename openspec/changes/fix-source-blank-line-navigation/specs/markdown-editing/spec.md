## ADDED Requirements

### Requirement: Vertical navigation across blank source lines

In Source and the source pane of Split Preview, Up and Down at the start of a blank line SHALL move to the start of the adjacent logical line when present, including after switching from Visual Edit. Shift+Up and Shift+Down SHALL move the selection head to the same targets while retaining the anchor. Movement SHALL preserve the document bytes, version and undo history.

#### Scenario: Blank line between a pipe table and prose

- **WHEN** the user switches from Visual Edit to Source with a table followed by a blank line and prose, places the caret at the start of the blank line and presses Down
- **THEN** the caret moves before the first character of the prose
- **AND** two Up presses return to the blank line and then the start of the table's last source row

#### Scenario: Extend across a blank line in Split Preview

- **WHEN** the user presses Shift+Down at the start of a blank line in the source pane of Split Preview
- **THEN** the selection covers that line's complete LF or CRLF ending
- **AND** Shift+Up returns the head to the anchor
