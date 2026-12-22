## ADDED Requirements

### Requirement: Explicit saves survive short repository updates
A manual save of a named file or a new Save As destination blocked by a running worktree mutation SHALL wait asynchronously for a bounded period and retry with fresh admission. It SHALL report delays and failures, preserve dirty edits and recovery on failure, and abandon stale requests without writing another tab or overwriting an intervening file.

#### Scenario: A new note can be saved after a short update
- **WHEN** the user chooses a new Markdown path inside a temporarily busy repository
- **THEN** no write occurs during the update
- **AND** the same unchanged note saves there after release without a second picker

#### Scenario: The picker returns a directory alias
- **WHEN** the native picker returns a different spelling of a repository directory for a file that does not exist yet
- **THEN** the destination uses the same repository admission as its resolved parent
- **AND** the selected filename remains unchanged by directory resolution

#### Scenario: Destination or origin changes during the wait
- **WHEN** the new destination appears, the tab is closed, replaced, edited or renamed, or a newer save supersedes it
- **THEN** the delayed request cannot replace the new file or write stale content

#### Scenario: A lock persists
- **WHEN** the repository stays busy beyond the wait or the destination is owned by recovery
- **THEN** the user sees actionable feedback and can save elsewhere without losing the draft

#### Scenario: A named destination changes
- **WHEN** a pending ordinary save resumes after Git changes the original bytes
- **THEN** normal external conflict handling still protects the changed destination
