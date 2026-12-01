## MODIFIED Requirements

### Requirement: Session restore for workspace root and open documents
The editor SHALL persist a session snapshot containing the current file-tree workspace root (when one is established), the ordered list of open saved Markdown document paths, and the active document path when it has a file path. The snapshot SHALL be stored in a dedicated `session.toml` under the Markion config directory, separate from `config.toml`. On launch with no CLI file/folder open intent, the editor SHALL restore that session: re-establish a still-valid workspace root and scan it asynchronously, reopen still-existing Markdown document paths as tabs, and focus the restored active document when it is among the reopened tabs and the user has not already edited or switched away from the initial draft. Untitled or recovery-only tabs SHALL NOT be written into the session snapshot. Missing paths SHALL be skipped on restore. Crash-recovery discovery and prompting SHALL continue during startup. A CLI file or folder open intent SHALL take precedence over the conflicting session fields for that launch while still allowing the recent-files list to load.

#### Scenario: Workspace root restores on launch
- **WHEN** the previous session recorded a workspace root that still exists and the app launches without a CLI open intent
- **THEN** that directory becomes the file-tree workspace root and is scanned asynchronously
- **AND** the Files panel shows the restored workspace instead of the empty-state placeholder

#### Scenario: Open saved tabs restore on launch
- **WHEN** the previous session recorded one or more saved Markdown paths that still exist and the app launches without a CLI file open intent
- **THEN** those documents reopen as tabs in the recorded order
- **AND** the recorded active path is focused when it is among the restored tabs and the initial draft is still untouched

#### Scenario: Missing session paths are skipped
- **WHEN** a recorded open-file or workspace-root path no longer exists at launch
- **THEN** that path is skipped without failing startup
- **AND** any remaining valid session paths still restore

#### Scenario: CLI open intent overrides session restore
- **WHEN** the app launches with a CLI file or folder open intent and a session snapshot also exists
- **THEN** the CLI intent is applied for the requested file or folder
- **AND** conflicting session restore for those fields is not applied on that launch

#### Scenario: Untitled tabs are not persisted in the session
- **WHEN** the only open tab is an untitled welcome or recovery document with no saved path
- **THEN** the session snapshot does not record that tab as an open file
- **AND** a previously recorded workspace root may still be persisted and restored

#### Scenario: Saved active document is available first
- **WHEN** a readable saved active document has slower inactive siblings
- **THEN** the editor SHALL publish it before waiting for those siblings to load
- **AND** later results SHALL preserve focus, edits and saved tab order and discard obsolete workspace results

## ADDED Requirements

### Requirement: Writing-first launch layout
A fresh launch SHALL use a collapsed Files pane for a single file or an empty draft and show Files for an explicitly opened folder. A saved manual visibility choice SHALL take precedence at startup.

#### Scenario: File opened from the desktop
- **WHEN** a single file is launched without a manual sidebar choice
- **THEN** the document receives the writing space and the sidebar remains one action away

#### Scenario: Returning users
- **WHEN** a configuration records an explicit visibility choice
- **THEN** launching the editor respects the saved layout
