## ADDED Requirements

### Requirement: Quick file and heading navigation
Quick Open SHALL search open tabs, recent documents and scanned workspace file paths, including mixed-script names and distinguishing parent paths. The `#` prefix SHALL search the active document outline. All matches SHALL be keyboard accessible without scanning disk or rebuilding a directory on each keystroke.

#### Scenario: Last of many similar names
- **WHEN** the user filters a ten-thousand-file workspace and selects the last matching file by keyboard
- **THEN** the selected file opens through normal tab handling without overwriting dirty work

#### Scenario: Jump after an update
- **WHEN** a heading search is confirmed after a document change
- **THEN** only a current heading can be used and no stale source offset is applied

### Requirement: Local reading continuity
Markion SHALL remember reading locations for saved documents across orderly restarts, allow disabling and clearing them and preserve the source and recovery state. It SHALL prefer the original paragraph when surrounding content changes, handle missing paths safely and follow in-app file moves.

#### Scenario: Paragraph moves after external editing
- **WHEN** a previously read paragraph is shifted by new preceding text before reopening
- **THEN** the saved location resumes at the matching paragraph within viewport constraints

#### Scenario: User clears reading memory
- **WHEN** the user disables reading memory and clears its entries
- **THEN** later launches do not restore those positions or write new ones while disabled

### Requirement: Pinned workspaces
The editor SHALL allow pinning a workspace independently of its recent rank, switching through normal workspace handling and removing a pin even when its folder is missing.

#### Scenario: Missing favorite
- **WHEN** a pinned directory disappears and the user removes its entry
- **THEN** it stays removed across restart and no file or unsaved tab is deleted

#### Scenario: Empty folder
- **WHEN** a user switches to a pinned empty workspace
- **THEN** the selected folder becomes current and dirty tabs remain intact
