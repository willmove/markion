## ADDED Requirements

### Requirement: Source caret reveal after navigation and editing

Outside typewriter mode the Source editor, including the editing side of Split, SHALL reveal the active caret row after keyboard navigation or an edit using the current wrapped layout. This per-tab correction SHALL move only as far as needed to expose the row with a small inset. It SHALL preserve the document version, derived caches and undo history.

#### Scenario: Jumping to the end of a long source file

- **WHEN** a keyboard move places the caret on the last wrapped row beyond the viewport
- **THEN** the source pane reveals that row and keeps the insertion point visible as typing wraps
- **AND** navigation alone leaves the original text unchanged

#### Scenario: Manual scrolling is respected

- **WHEN** a user scrolls away from the caret after a reveal has settled
- **THEN** repainting alone preserves the chosen scroll position
- **AND** typing there reveals the current caret while an already visible row stays in place
