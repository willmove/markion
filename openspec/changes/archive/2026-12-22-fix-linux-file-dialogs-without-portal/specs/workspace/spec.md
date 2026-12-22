## ADDED Requirements

### Requirement: Linux file and folder selection without a desktop portal
Markion SHALL support file and directory selection on Linux desktops with a local chooser when the desktop portal's FileChooser service is unavailable. Selecting a path SHALL use the same document or workspace actions as the normal portal path.

#### Scenario: Open a file or directory on a desktop without FileChooser
- **WHEN** a user requests Open or Open Folder on a Linux desktop without FileChooser and a compatible local chooser is available
- **THEN** an asynchronous local dialog allows the requested kind and count of paths
- **AND** a file with spaces or non-ASCII characters opens normally, or the selected directory becomes the workspace with the Files sidebar visible

#### Scenario: Portal responds or the user cancels
- **WHEN** the portal succeeds, the user cancels the dialog, or access is denied
- **THEN** Markion does not launch another chooser
- **AND** cancellation or denial leaves the active document, unsaved changes and workspace unchanged

#### Scenario: No usable chooser
- **WHEN** the desktop portal and supported local chooser are both unavailable
- **THEN** Open and Open Folder report failure and preserve the current workspace and documents
