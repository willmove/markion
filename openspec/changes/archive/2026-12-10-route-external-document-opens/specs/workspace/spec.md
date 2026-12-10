## ADDED Requirements

### Requirement: External document opens can reuse a running Markion window
Markion SHALL route supported external document paths to a running window when Single-instance behavior is enabled. When disabled, an external request SHALL open in a separate process if Markion is already running. A cold launch SHALL open the requested paths and honor them ahead of configured startup behavior.

#### Scenario: Reuse a running window
- **WHEN** the user opens a document from the operating system with Single-instance behavior enabled
- **THEN** the running window receives the file and requests foreground activation
- **AND** an already-open document receives focus without duplicating its tab

#### Scenario: Open multiple selected documents
- **WHEN** a launch request includes multiple documents or the file manager delivers them as adjacent launches with Single-instance behavior enabled
- **THEN** each distinct opened document occupies its own tab in the receiving window
- **AND** existing open tabs and unsaved work are preserved

#### Scenario: Independent launch and live preference changes
- **WHEN** the user disables Single-instance behavior and opens another file externally
- **THEN** the file opens in a new process without requiring the current window to restart

#### Scenario: Cold launch with more than one file
- **WHEN** no eligible window is running and a launch supplies multiple documents
- **THEN** Markion opens them as separate tabs in its new window
- **AND** conflicting startup content is skipped

#### Scenario: Handoff unavailable
- **WHEN** the destination has exited or its endpoint cannot accept a request
- **THEN** Markion launches normally with the requested files
