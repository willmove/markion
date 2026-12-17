## MODIFIED Requirements

### Requirement: Read mode preview width
In Read mode and Visual Edit mode, the editor SHALL constrain rendered content to a default maximum width of 800px unless an explicit reading measure replaces that cap, and center that content within the available pane. The editor SHALL provide a persisted "Preview adaptive width" preference that is disabled by default; when enabled, Read mode and Visual Edit mode rendered content SHALL use the full available pane width. This width preference SHALL NOT affect Edit mode or Split Preview mode.

#### Scenario: Read mode defaults to readable width
- **WHEN** the active view mode is Read and Preview adaptive width is disabled and no reading measure is set
- **THEN** rendered preview content is centered and constrained to a maximum width of 800px

#### Scenario: Adaptive width restores full-width Read mode
- **WHEN** the active view mode is Read and Preview adaptive width is enabled
- **THEN** rendered preview content uses the full available preview pane width

#### Scenario: Visual Edit mode defaults to readable width
- **WHEN** the active view mode is Visual Edit and Preview adaptive width is disabled and no reading measure is set
- **THEN** rendered visual edit content is centered and constrained to a maximum width of 800px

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

## ADDED Requirements

### Requirement: Direct navigation from the writing surface
The normal writing chrome SHALL expose a localized Quick Open control. Its full presentation SHALL reflect the effective binding when assigned. It SHALL adapt to constrained widths, leave document tabs usable and hide with the rest of the chrome in immersion. The picker SHALL expose files, commands and headings as pointer actions while preserving keyboard prefixes, focus restoration, query text and composition safety.

#### Scenario: Find a heading from the toolbar
- **WHEN** the writer opens navigation from the toolbar, types a title and chooses heading mode
- **THEN** the title remains in the query and confirmation uses the current outline

#### Scenario: Switch while composing
- **WHEN** a writer has marked text in Quick Open and attempts to change mode
- **THEN** a mode action does not replace the composition or modify the document

### Requirement: Writing surface orientation
The active tab SHALL have a theme-derived marker independent of its title. Normal save feedback SHALL distinguish pending and saved states and retain error feedback. An empty new Visual Edit document SHALL offer navigation and examples near the insertion area without covering or moving the editable first line.

#### Scenario: Start writing immediately
- **WHEN** the writer types the first character in a fresh Visual Edit document
- **THEN** the affordances disappear without adding placeholder text or an undo step

#### Scenario: Unsaved work
- **WHEN** editing leaves pending changes
- **THEN** a localized save-state label remains legible alongside its visual indication
