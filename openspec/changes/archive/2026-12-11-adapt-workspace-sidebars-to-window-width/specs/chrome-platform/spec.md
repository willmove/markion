## ADDED Requirements

### Requirement: Workspace sidebars adapt to available width

In both Compact and Standard chrome, Markion SHALL derive the left sidebar and detached Outline layout from the usable workspace width during window resizing. It SHALL use the preferred widths when they fit, reduce docked widths toward their existing minima to reserve space for the document, and collapse the detached Outline first when both minimum widths cannot fit. It SHALL also collapse the last pane if its minimum width cannot fit. Collapsed panes and their dividers SHALL give their space to the workspace. The width budget SHALL account for interface zoom and space occupied by a docked AI panel.

#### Scenario: Both enabled panes respond to a shrinking window
- **WHEN** the user drags a wide window with Files and a detached Outline to progressively narrower widths
- **THEN** the visible panes fit the space available beside the document
- **AND** the detached Outline collapses before the left pane
- **AND** a narrower window collapses the left pane and gives the document the entire remaining workspace width

#### Scenario: Expanding restores the requested layout
- **WHEN** space returns after automatic compression or collapse
- **THEN** enabled panes dock again as space permits and recover their saved widths when space allows
- **AND** panes the user closed manually stay closed
- **AND** neither automatic width changes nor collapse overwrite the saved preferred widths or visibility

#### Scenario: A collapsed sidebar remains accessible
- **WHEN** the user invokes the existing control for Files or Outline and the requested pane cannot dock
- **THEN** the pane opens over the workspace on its configured side without reducing document width further
- **AND** Escape dismisses that temporary pane without changing the saved visibility setting
- **AND** widening the window sufficiently docks the pane again

#### Scenario: Resizing preserves the document and sidebar context
- **WHEN** an open document moves between wide and narrow workspace layouts
- **THEN** its selection, text, version, dirty state, undo history and per-version derived Markdown caches are preserved
- **AND** the left sidebar restores its selected tab and both panes retain their navigation state
- **AND** a pending file-name input remains reachable if the file tree collapses
