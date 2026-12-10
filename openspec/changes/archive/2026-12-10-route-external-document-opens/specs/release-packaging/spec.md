## ADDED Requirements

### Requirement: Desktop packages advertise Markdown document handling
Desktop package metadata SHALL advertise Markion as able to edit Markdown in macOS bundles and handle Markdown in Linux desktop entries. Linux desktop entries SHALL accept multiple paths. Windows SHALL accept all document paths passed by Explorer or an existing user file association.

#### Scenario: Open Markdown from a desktop file manager
- **WHEN** the user selects packaged Markion through Open With
- **THEN** the launcher passes the selected Markdown documents to Markion for its configured external-open routing
