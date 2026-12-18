## ADDED Requirements

### Requirement: Cancelling unchanged marked input
The editor SHALL finish composition feedback when the marked range becomes empty. When cancellation restores the exact pre-composition source, the editor SHALL reconcile unsaved state and retain the user's earlier undo and redo history.

#### Scenario: Cancel in a saved document
- **WHEN** the user starts Pinyin at a caret and cancels without committing
- **THEN** the original saved text remains clean and the status stops reporting composition

#### Scenario: Cancel after a genuine edit
- **WHEN** the user cancels a composition that followed an unsaved edit
- **THEN** the prior edit stays unsaved and one Undo reaches that edit
