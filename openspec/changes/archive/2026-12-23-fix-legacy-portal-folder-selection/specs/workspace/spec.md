## ADDED Requirements

### Requirement: Linux portals with file-only support
When the Linux FileChooser explicitly advertises a version below 3, Markion SHALL use the local directory chooser for Open Folder and retain the portal for Open File.

#### Scenario: File-only portal
- **WHEN** a portal reports FileChooser version 2 and the user chooses Open Folder
- **THEN** Markion shows one local directory chooser without sending an unsupported directory request to the portal

#### Scenario: Capable portal
- **WHEN** FileChooser version 3 or later processes a folder request
- **THEN** the portal handles it and cancellation or denial does not start a local chooser

### Requirement: UKUI Save As filename preservation
On Linux UKUI, Save As SHALL identify the target format and preserve an explicitly entered compatible extension without appending another. Markion SHALL continue to supply the target extension for a missing extension.

#### Scenario: Save a Markdown file on UKUI
- **WHEN** the user enters `copy.md` in Save As and confirms
- **THEN** the new document is saved as `copy.md` and the source is unchanged

#### Scenario: Native filters on other desktops
- **WHEN** a user opens a format-specific save dialog on a different desktop
- **THEN** Markion retains that desktop's normal file type filtering
