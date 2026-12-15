## ADDED Requirements

### Requirement: Each external save conflict action has a distinct outcome
Markion SHALL apply only the selected external conflict action to the originating document. Save a Copy SHALL open a destination picker without reloading the file or discarding pending edits. Cancellation SHALL preserve dirty text, undo history and existing recovery data.

#### Scenario: Save a copy of divergent edits
- **WHEN** an external change conflicts with unsaved edits and the user selects Save a Copy and a different destination
- **THEN** the destination holds the local edits and the original file retains the external bytes

#### Scenario: A user cancels either dialog
- **WHEN** the user cancels the conflict prompt or the copy picker
- **THEN** neither file nor local edits are discarded and the user can retry

#### Scenario: Reload and overwrite remain distinct
- **WHEN** the user chooses Overwrite
- **THEN** the local edits replace the disk content
- **AND** only an explicit Reload replaces the edited buffer with the external content
