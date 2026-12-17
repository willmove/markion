## MODIFIED Requirements

### Requirement: Overflowing file tree exposes a draggable scrollbar
The Files sidebar list SHALL provide a visible, right-side vertical scrollbar whenever the currently rendered file-tree rows exceed the visible list height. Dragging that scrollbar with the left mouse button SHALL change the visible rows and SHALL update the thumb position to match the list's scroll offset. Wheel and trackpad scrolling SHALL continue to work. The thumb SHALL hide when the rendered rows fit. Workspace scanning, hidden-entry filtering, interactive expansion, the bounded number of rows built per frame, and horizontal overflow for long names SHALL remain unchanged.

#### Scenario: Overflowing file tree exposes a scrollbar
- **WHEN** the Files sidebar is visible
- **AND** the rendered file-tree rows do not fit in the visible list height
- **THEN** a right-side vertical scrollbar thumb is shown
- **AND** dragging the thumb with the left mouse button scrolls the file-tree rows

#### Scenario: Fitting file tree hides the scrollbar
- **WHEN** the Files sidebar is visible
- **AND** the rendered file-tree rows fit in the visible list height
- **THEN** no vertical scrollbar thumb is shown for the file tree

#### Scenario: File tree wheel scrolling is preserved
- **WHEN** the Files sidebar is visible
- **AND** the user scrolls the file-tree list with the mouse wheel or trackpad
- **THEN** the list scrolls as it did before the draggable scrollbar was added
- **AND** the scrollbar thumb, when shown, moves to reflect the new scroll offset

#### Scenario: File tree bounded rendering is unchanged
- **WHEN** a folder or query yields more than 300 entries
- **THEN** scrolling reaches every match, including the last, with bounded per-frame row construction
- **AND** inline editing, selection, drop targets and horizontal scrolling remain available
- **AND** unrelated document edits SHALL reuse the unchanged filter and expansion result

### Requirement: Open documents SHALL observe external file changes safely
Markion SHALL periodically compare every named open tab with its last known on-disk identity and SHALL also compare synchronously before save. A clean tab whose file changed and which has no pending redo from an unresolved conflict SHALL reload the new source in the same tab with user-facing status. A dirty tab, or a tab whose file disappeared, SHALL preserve its in-memory source and enter an explicit conflict state until the user chooses Reload, Overwrite, or Save a Copy.

#### Scenario: Clean tab reloads an external edit
- **WHEN** a named clean tab's on-disk bytes change externally without pending redo from an unresolved conflict
- **THEN** the same tab reloads the complete new source and refreshes its disk identity
- **AND** tab identity and unrelated tabs are preserved

#### Scenario: Dirty tab preserves both versions
- **WHEN** a named dirty tab's on-disk bytes change externally
- **THEN** Markion retains the dirty in-memory source and does not overwrite the disk file
- **AND** the conflict UI identifies the file and exposes Reload, Overwrite, and Save a Copy

#### Scenario: Open file is deleted externally
- **WHEN** the destination of an open tab disappears
- **THEN** Markion retains the in-memory document and reports the missing destination
- **AND** no automatic save recreates it without an explicit user action

#### Scenario: Undo after cancelling a conflict
- **WHEN** the user cancels conflict resolution and undoes back to the saved source
- **THEN** background checks SHALL preserve the unresolved conflict and the ability to redo the local edits
- **AND** the external file remains untouched

#### Scenario: Linux conflict dialog shows the complete file path
- **WHEN** a long path or localized explanation exceeds the default dialog width on Linux
- **THEN** the entire message SHALL be readable through wrapping or scrolling
- **AND** Reload, Overwrite, Save a Copy and Cancel remain accessible, with Cancel as the default

#### Scenario: A pending disk check finishes after a save detects divergence
- **WHEN** a disk check observes unchanged contents before an external edit and returns after a save has reported the conflict
- **THEN** the older result SHALL leave the newer conflict and local history intact
- **AND** cancelling and undoing back to the saved text SHALL still allow redo after later disk checks

#### Scenario: Quiet background observation
- **WHEN** disk checks find no visible change
- **THEN** the checks SHALL NOT trigger redundant redraws or overwrite newer operation feedback
- **AND** an inactive window uses slower periodic checks and requests a fresh check on activation
- **AND** pre-save verification and stale-result rejection remain in force
