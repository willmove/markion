## ADDED Requirements

### Requirement: macOS saves remain usable during folder access requests
After a synchronized document file has been atomically published on macOS, a delayed or denied request to open its parent for best-effort directory synchronization SHALL leave the editor responsive and allow the completed write to be recorded. File synchronization and external-change checks SHALL remain mandatory. The macOS Markdown save sheet SHALL show how to navigate by path and cancel with the keyboard.

#### Scenario: Folder permission is pending after saving a chosen file
- **WHEN** the selected file was published and opening its containing folder awaits a system privacy decision
- **THEN** the editor can finish the save, display the new filename and accept input while directory synchronization is pending
- **AND** granting or denying folder access does not cause a second document write

#### Scenario: File synchronization fails
- **WHEN** the temporary file cannot be synchronized
- **THEN** the existing destination remains intact, the draft remains dirty and the error reaches the editor

#### Scenario: Pointer navigation is unavailable
- **WHEN** the Markdown save sheet appears
- **THEN** its localized hint identifies Command-Shift-G for direct folder entry and Escape for cancellation

### Requirement: Independent macOS save to a new path
The macOS File menu SHALL offer a save action that accepts a complete path without opening the system file browser. It SHALL share the regular document identity checks, extension handling, Git admission and completion behavior, and SHALL never overwrite an existing entry.

#### Scenario: Save without using the folder list
- **WHEN** the user enters an absolute path or a path under `~/` for a new file in an existing directory
- **THEN** Markion saves the current document at the normalized path and updates its tab and recovery state

#### Scenario: Invalid name, collision or cancellation
- **WHEN** the user enters an invalid path, chooses an occupied name, cancels, or another file appears before publication
- **THEN** the original document and existing files remain intact, and unsaved changes and recovery remain available
