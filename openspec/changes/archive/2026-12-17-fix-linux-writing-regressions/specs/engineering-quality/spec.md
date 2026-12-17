## ADDED Requirements

### Requirement: Bounded distant caret reveal
After a distant jump in a virtualized draft the editor SHALL reveal the target row and keep subsequent typing and caret follow from repeatedly laying out the intervening document. The source, cursor and viewport SHALL agree after edits and undo.

#### Scenario: Edit a distant tail after scrolling
- **WHEN** a writer scrolls a mixed long document, moves to its end, types a burst and saves
- **THEN** the visible rows follow the end without repeatedly rendering the skipped rows, the saved bytes match the input and undo restores the original text
