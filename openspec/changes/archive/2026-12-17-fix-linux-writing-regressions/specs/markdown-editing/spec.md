## ADDED Requirements

### Requirement: Untitled history restores modification state
Undo and redo for untitled drafts SHALL restore the modification state of the corresponding history entry. Named documents SHALL continue comparing content to their live disk identity.

#### Scenario: Undo the first edit of a blank draft
- **WHEN** the writer types into a new blank document and undoes the change
- **THEN** the blank draft is clean and can close without a save prompt, and redoing the edit makes the draft dirty again

#### Scenario: Return to unsaved work
- **WHEN** undo returns to a dirty untitled draft, including a recovered draft
- **THEN** unsaved work remains protected
