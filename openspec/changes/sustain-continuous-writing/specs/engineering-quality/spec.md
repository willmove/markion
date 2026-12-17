## ADDED Requirements

### Requirement: Sustained writing evidence
The editor SHALL preserve versioned derived state and avoid repeating unchanged calculations during continuous editing. Native acceptance SHALL distinguish single events, bursts, delayed work and save timing.

#### Scenario: Edit then navigate through a long draft
- **WHEN** a series of edits precedes a jump to previously offscreen rows
- **THEN** the final source and displayed positions agree with the current version and obsolete work cannot change the view

#### Scenario: Review evidence
- **WHEN** a burst reaches the native editor
- **THEN** measurements distinguish event delivery, application activity, frame submission, observable coalescing and missing observations with final source verification

#### Scenario: Traverse many virtual rows without another edit
- **WHEN** scrolling a long document across repeated paints of the same version
- **THEN** shaped navigation geometry is limited to recently painted rows and active caret or requested targets, and linked identity entries expire with it

#### Scenario: Scroll past a standalone Markdown image
- **WHEN** a versioned image block is painted repeatedly
- **THEN** caption, sizing and resize eligibility use derived block data without parsing the document again, while mutations still check the current source
