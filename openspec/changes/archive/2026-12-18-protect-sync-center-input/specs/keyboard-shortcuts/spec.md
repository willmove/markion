## ADDED Requirements

### Requirement: Active shortcut capture consumes keyboard events
An active shortcut recorder SHALL consume the combination it evaluates, including conflicts, so the underlying action and native menu cannot also run.

#### Scenario: Capturing a menu shortcut already in use
- **WHEN** a user assigns the current Open shortcut to New
- **THEN** the recorder displays the conflict and no file picker opens
