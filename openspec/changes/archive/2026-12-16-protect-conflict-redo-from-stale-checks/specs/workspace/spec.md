## MODIFIED Requirements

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
