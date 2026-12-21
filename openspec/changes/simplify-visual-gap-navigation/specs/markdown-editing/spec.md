## MODIFIED Requirements

### Requirement: Visual Edit whitespace activation
The system SHALL keep source-backed whitespace ranges available for exact caret mapping. In Visual Edit, a `Whitespace` row SHALL remain that source range's hit target and SHALL NOT be wrapped in a source-island box (border, monospace styling, or differentiated background). Source islands SHALL remain reserved for blocks whose source has no rendered visual form or for inline runs whose source/display mapping is ambiguous.

When the previous block leaves its own line ending in a gap between blocks, the editor SHALL exclude that complete LF or CRLF from the blank lines. A whitespace row that lies strictly between two other blocks and contains at least one newline SHALL treat its first newline as the structural block separator: that separator occupies the rendered paragraph spacing and MUST NOT add a body-height blank line. Each further newline in the same row SHALL occupy one body paragraph line, capped at the existing pathological bound. A leading whitespace row, and a whitespace row that reaches the document end, SHALL occupy one body paragraph line per newline in the row and SHALL NOT add a further phantom line for the caret sitting at the document end. An empty document-end insertion row (the row that exists so the caret can sit after a block that already consumed its own line ending) SHALL NOT occupy a body-height blank line.

The row SHALL present an I-beam pointer and accept pointer placement onto an existing offset inside its source range, including a structural separator whose only extent is paragraph spacing. Clicking a whitespace row SHALL move the caret into that range and MUST NOT insert a newline or otherwise mutate the document text, version, dirty state, undo history, or derived Markdown caches. When the source caret owns a whitespace row, Visual Edit SHALL paint a normal writing caret for an editable empty line in that row and SHALL accept subsequent typed text at the exact source caret position. Typing into an explicitly activated separator SHALL preserve both adjacent blocks and supply any required separation as part of the same undoable edit. Landing offsets SHALL lie inside the whitespace source range. An explicit gap click SHALL target the separator after the preceding content line ending. A shared cell endpoint remains part of the table when editing that cell.

#### Scenario: Clicking a blank line between headings places the caret without mutation
- **WHEN** the Visual Edit caret belongs to a rendered heading and the user clicks the blank-line `Whitespace` row between that heading and another heading
- **THEN** the caret moves onto an existing offset inside that whitespace range (`source_range.start` for a single-newline gap)
- **AND** the document text, version, dirty state, undo history, and derived Markdown cache identity remain unchanged
- **AND** the gap row presents an insertion caret

#### Scenario: Clicking a blank line between a heading and a paragraph places the caret without mutation
- **WHEN** the Visual Edit caret belongs to a rendered block and the user clicks the blank-line `Whitespace` row between a heading and a paragraph
- **THEN** the caret moves onto an existing offset inside that whitespace range
- **AND** the document text, version, dirty state, undo history, and derived Markdown cache identity remain unchanged
- **AND** the gap row becomes the caret-owning typing surface

#### Scenario: Typing after a gap click inserts at the existing newline
- **WHEN** the user clicks the blank-line row between `## [Unreleased]` and `## [16.1.7]` in a changelog-like document and types text
- **THEN** the typed bytes insert at the existing separator newline so a paragraph appears between the two headings
- **AND** the following heading’s first content byte is not consumed
- **AND** the edit does not insert an extra blank line beyond the newline that was already authored

#### Scenario: Structural Enter activates an insertion line
- **WHEN** the user presses Enter from a heading in Visual Edit and the structural edit creates a new source-backed insertion line
- **THEN** the owning visual row presents the caret and accepts subsequent typed text at the exact source position regardless of whether the parser retains the newline in the heading range

#### Scenario: Intentional source caret movement preserves whitespace editing
- **WHEN** keyboard navigation or reveal logic moves the source caret into an existing whitespace-only range
- **THEN** the owning whitespace row provides the source-backed editing affordance without recomputing the document's cached Markdown-derived state

#### Scenario: Whitespace row owning the caret renders a caret line, not a source island
- **WHEN** the source caret owns a whitespace row in Visual Edit — for example after clicking it, after creating a blank line by pressing Enter, or after pressing Down or Up onto an existing blank line
- **THEN** the row paints a thin insertion caret and no border, monospace styling, or differentiated background
- **AND** a structural separator keeps paragraph-spacing extent while the caret owns it
- **AND** typed text is inserted into the canonical Markdown source at the caret position through the same dirty-state, undo/redo, autosave, and per-tab isolation paths as any other edit

#### Scenario: Whitespace row not owning the caret stays an empty line
- **WHEN** a whitespace row does not own the source caret
- **THEN** a structural separator still occupies paragraph spacing and every additional authored blank line still occupies body line height
- **AND** the row remains pointer-editable
- **AND** it does not paint an insertion caret until it owns the caret

#### Scenario: A single inter-block newline is paragraph spacing
- **WHEN** Visual Edit displays two blocks separated by exactly one newline that belongs to a whitespace row
- **THEN** that row occupies the rendered paragraph spacing and does not add a body-height blank line
- **AND** increasing paragraph spacing increases the row's occupied extent
- **AND** the source text is unchanged

#### Scenario: Newlines beyond the separator stay body lines
- **WHEN** a whitespace row between two blocks contains more than one newline
- **THEN** the first newline occupies paragraph spacing
- **AND** each remaining newline occupies one body paragraph line

#### Scenario: A normal trailing newline does not paint a blank line
- **WHEN** a block ends with its own line ending at the document end, so the only following whitespace row has an empty source range
- **THEN** Visual Edit does not paint a body-height blank line for that row
- **AND** the caret can still be placed at the document end
- **AND** an additional authored newline after that block occupies one body paragraph line

#### Scenario: Typing into a structural separator moves following content
- **WHEN** the user types a line of text into a single-newline gap between two blocks
- **THEN** the new line occupies body line height
- **AND** rendered content below that gap moves down

#### Scenario: Explicit writing below a table with a missing pipe
- **WHEN** the last row ends in an unpiped cell and the user clicks the gap before the next paragraph
- **THEN** typing there creates text outside the table and leaves the following paragraph intact
- **AND** moving to the end of that cell paints the caret inside the cell and typing there edits that cell

### Requirement: Layout-aware Visual Edit navigation
When Visual Edit is active, vertical and line-boundary navigation SHALL follow the painted visual layout rather than only logical Markdown source lines. Up/Down and their selection variants SHALL retain a preferred horizontal coordinate across wrapped lines and adjacent visual blocks, while Home/End SHALL target the active painted line in rendered content. Up/Down and their selection variants SHALL pass over structural spacing between blocks and visit each additional authored empty line once. Explicit pointer placement and Enter SHALL still support writing between blocks. Leading and trailing writing positions remain reachable without changing Markdown or history.

#### Scenario: Up and Down traverse wrapped visual lines
- **WHEN** a rendered paragraph or other editable visual block wraps onto multiple painted lines
- **AND** the user presses Up or Down
- **THEN** the caret moves to the closest valid source-backed position on the adjacent painted line
- **AND** it does not skip directly to the previous or next logical Markdown line

#### Scenario: Vertical navigation retains preferred horizontal position
- **WHEN** the user presses Up or Down repeatedly across painted lines with different lengths
- **THEN** Visual Edit retains the initial preferred horizontal coordinate
- **AND** each target is the closest valid caret position on that line

#### Scenario: Vertical navigation crosses visual blocks
- **WHEN** Up or Down moves past the first or last painted line of the active visual block
- **THEN** the caret moves to the closest source-backed position in the adjacent visual block
- **AND** a virtualized target row is revealed before the pending movement is completed

#### Scenario: Up from the start of a paragraph whose line above is a heading
- **WHEN** the user presses Up at the beginning of a paragraph separated from a heading by an ordinary Markdown blank line
- **THEN** the caret reaches the heading in one step

#### Scenario: A second vertical move continues past the gap row
- **WHEN** the first move reached the only extra blank line between blocks
- **THEN** a second move in that direction reaches the next content block

#### Scenario: A blank line is reachable by arrows as well as click and Enter
- **WHEN** the author adds an extra blank line
- **THEN** it supports arrow navigation, clicks and Enter while structural spacing is available by explicit placement

#### Scenario: Cross ordinary paragraph spacing
- **WHEN** consecutive blocks are separated by one ordinary Markdown blank line
- **THEN** a single vertical key crosses to the adjacent block in either direction
- **AND** Up from prose beneath an editable table reaches the bottom row even when its final source cell has no closing pipe

#### Scenario: Vertical navigation lands on a blank-line row between content blocks
- **WHEN** three or four consecutive line endings separate paragraphs
- **THEN** one or two additional empty lines respectively are reachable with a full-height caret

#### Scenario: Leave the last table with Down
- **WHEN** Down leaves the final row of the last editable table
- **THEN** an insertion position below the table is available without editing the document
- **AND** typing produces a paragraph outside the table while Up can return to the table

#### Scenario: A vertical move reaches a leading or trailing blank line at the document edge
- **WHEN** the only rows beyond the active block in the move direction are blank-line gap rows up to the start or end of the document
- **THEN** the move lands on an existing offset inside the gap row (`Whitespace.source_range.start` for a single-newline gap) instead of becoming a dead no-op

#### Scenario: Selection navigation uses visual targets
- **WHEN** the user invokes Select Up or Select Down in Visual Edit
- **THEN** the selection head uses the same layout-aware target as ordinary vertical movement
- **AND** the canonical source selection remains normalized and UTF-8 safe

#### Scenario: Home and End use the painted line in rendered content
- **WHEN** the Visual Edit caret is in a wrapped rendered line and the user presses Home or End
- **THEN** the caret moves to the first or last valid source-backed position of that painted line
- **AND** explicit source islands retain source-line Home/End behavior
