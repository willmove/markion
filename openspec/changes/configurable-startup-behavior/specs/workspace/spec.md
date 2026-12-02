## ADDED Requirements

### Requirement: Configurable startup document
Preferences → General SHALL offer localized startup choices for restoring the previous session, starting with a blank document, opening a specific supported text file, and opening a specific folder. Choosing a specific file or folder SHALL offer a native path picker, show the configured path, and allow it to be changed. Cancelling the picker SHALL keep the current preference. The choice and its path SHALL persist in `config.toml` and take effect on the next launch. Missing or unrecognized choices and Reset Preferences SHALL use Restore previous session by default. Explicit CLI open requests SHALL take precedence.

#### Scenario: Blank document
- **WHEN** Blank document is saved and the app launches without a CLI open request
- **THEN** the editor opens an untitled blank draft with no workspace or restored tabs

#### Scenario: Configured file
- **WHEN** a readable supported text file is selected and the app launches without a CLI open request
- **THEN** the editor opens that file without reopening previous tabs
- **AND** the file open preserves any draft the user edits before the file is ready

#### Scenario: Configured folder
- **WHEN** an accessible folder is selected and the app launches without a CLI open request
- **THEN** the folder becomes the workspace root and is scanned in the background
- **AND** the editor opens a blank draft without reopening previous tabs

#### Scenario: Configured target unavailable
- **WHEN** the startup mode specifies a file or folder whose path is absent, unsupported, inaccessible, or of the wrong type
- **THEN** the editor opens a blank draft and displays localized feedback
- **AND** the saved setting remains available to be corrected in Preferences

#### Scenario: Explicit open request
- **WHEN** the app launches with a CLI file or folder request, regardless of the saved startup choice
- **THEN** the explicit request determines what opens for that launch

## MODIFIED Requirements

### Requirement: Session restore for workspace root and open documents
The editor SHALL persist a session snapshot containing the current file-tree workspace root (when one is established), the ordered list of open saved document paths, and the active document path when it has a file path. The snapshot SHALL be stored in a dedicated `session.toml` under the Markion config directory, separate from `config.toml`. On launch with Restore previous session selected and without a CLI open request, the editor SHALL re-establish a still-valid workspace root and scan it asynchronously, reopen still-existing supported document paths as tabs, and focus the restored active document when it is among the reopened tabs and the user has not already edited or switched away from the initial draft. Untitled or recovery-only tabs SHALL NOT be written into the session snapshot. Missing paths SHALL be skipped on restore. Recent files, recent workspaces, chrome layout, and crash-recovery discovery and prompting SHALL remain available for every startup choice and for explicit CLI launch requests.

#### Scenario: Workspace root restores on launch
- **WHEN** Restore previous session applies and the previous session recorded a workspace root that still exists
- **THEN** that directory becomes the file-tree workspace root and is scanned asynchronously
- **AND** the Files panel shows the restored workspace instead of the empty-state placeholder

#### Scenario: Open saved tabs restore on launch
- **WHEN** Restore previous session applies and the previous session recorded one or more supported document paths that still exist
- **THEN** those documents reopen as tabs in the recorded order
- **AND** the recorded active path is focused when it is among the restored tabs and the initial draft is still untouched

#### Scenario: Missing session paths are skipped
- **WHEN** a recorded open-file or workspace-root path no longer exists at launch and Restore previous session applies
- **THEN** that path is skipped without failing startup
- **AND** any remaining valid session paths still restore

#### Scenario: CLI open intent overrides session restore
- **WHEN** the app launches with a CLI file or folder open request and a session snapshot also exists
- **THEN** the CLI request is applied without restoring previous documents or the workspace root

#### Scenario: Untitled tabs are not persisted in the session
- **WHEN** the only open tab is an untitled draft or recovery document with no saved path
- **THEN** the session snapshot does not record that tab as an open file
- **AND** a previously recorded workspace root may still be persisted and restored

#### Scenario: Saved active document is available first
- **WHEN** Restore previous session applies and a readable saved active document has slower inactive siblings
- **THEN** the editor publishes it before waiting for those siblings to load
- **AND** later results preserve focus, edits and saved tab order and discard obsolete workspace results
