## ADDED Requirements

### Requirement: Dormant tabs retain the reading position
Markion SHALL preserve the top visible block and offset within that block when an unchanged reading preview is rebuilt after dormancy, subject to viewport bounds and explicit navigation.

#### Scenario: Return to a scrolled preview
- **WHEN** the user scrolls a long preview, switches tabs and returns without editing the document
- **THEN** the preview resumes at the same reading position while inactive preview rows can be released

#### Scenario: Replace a dormant document
- **WHEN** the preview source is replaced before reactivation
- **THEN** Markion SHALL discard the old reading position
