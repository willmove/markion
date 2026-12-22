## ADDED Requirements

### Requirement: Idle recovery leaves unrelated notes writable
After repository assessment, pending staging or integration recovery SHALL retain its journal and protect affected paths and their containing folders. When the affected paths are known, unrelated notes in that repository SHALL remain editable and writable. A live worktree mutation SHALL retain exclusive admission.

#### Scenario: A previous commit stopped with a staged note
- **WHEN** a checkpoint protects one staged file and the user saves a new sibling note
- **THEN** the sibling saves locally without changing the staged file, index or recovery record
- **AND** saving the protected file directs the user to recovery

#### Scenario: An interrupted update is assessed on restart
- **WHEN** recovery identifies affected worktree paths after restarting
- **THEN** those paths stay protected while a new unrelated Markdown destination is available
- **AND** starting a competing synchronization cannot bypass recovery
