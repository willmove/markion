## ADDED Requirements

### Requirement: Durable replacement with inherited permissions
Atomic replacement SHALL finish writing the temporary file and applying inherited permissions before its final file synchronization and publication. It SHALL avoid a redundant intermediate full sync.

#### Scenario: Replace an existing draft
- **WHEN** a draft with explicit permission flags is saved
- **THEN** the new contents and inherited flags are synchronized before rename and the existing parent synchronization still runs

#### Scenario: Fail before rename
- **WHEN** setting permissions or the final synchronization fails
- **THEN** the previous file survives, the temporary file is removed and the edit remains unsaved
