## ADDED Requirements

### Requirement: Temporary immersive writing
The writer SHALL have a visible way to hide auxiliary panels temporarily, exit in one action and restore panel state, selection, focus and viewport. Focus and typewriter modes SHALL remain independently controlled. Escape SHALL yield to active composition, dialogs, transient controls and Find before leaving immersion.

#### Scenario: Resume the original layout
- **WHEN** the writer enters and exits immersion on the same unchanged tab
- **THEN** its original panels, selection, scroll position and focus return without modifying the document or saved layout

#### Scenario: Preserve new work
- **WHEN** the writer edits or switches documents during immersion and exits
- **THEN** the active document retains its current edits and caret without applying a stale selection

#### Scenario: Dismiss inner interactions first
- **WHEN** Find is open in immersion and Escape is pressed
- **THEN** Find closes and immersion remains until a subsequent unconsumed Escape

## MODIFIED Requirements

### Requirement: Read mode preview width
In Read mode and Visual Edit mode, the editor SHALL constrain rendered content to a default maximum width of 860px unless an explicit reading measure replaces that cap, and center that content within the available pane. The editor SHALL provide a persisted "Preview adaptive width" preference that is disabled by default; when enabled, Read mode and Visual Edit mode rendered content SHALL use the full available pane width. This width preference SHALL NOT affect Edit mode or Split Preview mode.

#### Scenario: Read mode defaults to readable width
- **WHEN** the active view mode is Read and Preview adaptive width is disabled and no reading measure is set
- **THEN** rendered preview content is centered and constrained to a maximum width of 860px

#### Scenario: Adaptive width restores full-width Read mode
- **WHEN** the active view mode is Read and Preview adaptive width is enabled
- **THEN** rendered preview content uses the full available preview pane width

#### Scenario: Visual Edit mode defaults to readable width
- **WHEN** the active view mode is Visual Edit and Preview adaptive width is disabled and no reading measure is set
- **THEN** rendered visual edit content is centered and constrained to a maximum width of 860px

#### Scenario: Adaptive width restores full-width Visual Edit mode
- **WHEN** the active view mode is Visual Edit and Preview adaptive width is enabled
- **THEN** rendered visual edit content uses the full available pane width

#### Scenario: Split Preview mode remains full pane width
- **WHEN** the active view mode is Split Preview
- **THEN** rendered preview content uses the full preview pane width regardless of the Preview adaptive width preference

#### Scenario: Edit mode remains full pane width
- **WHEN** the active view mode is Edit
- **THEN** the source editing surface uses the full pane width regardless of the Preview adaptive width preference

#### Scenario: First preview after immersion
- **WHEN** a writer enters and exits immersion in Visual Edit before opening Split for the first time
- **THEN** the preview opens at the same location as a direct switch from Visual Edit
