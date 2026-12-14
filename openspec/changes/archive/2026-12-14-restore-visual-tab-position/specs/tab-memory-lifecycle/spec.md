## ADDED Requirements

### Requirement: Visual Edit resumes each open tab's viewport after dormancy

When a user returns to an unchanged Markdown tab in Visual Edit, Markion SHALL restore the top visible block and the offset within it, subject to the current layout's scroll range. Each tab SHALL retain its own source caret or selection independently of that viewport. Explicit navigation and typewriter centering SHALL continue to take precedence.

#### Scenario: Return to a reading position away from the caret
- **WHEN** the user scrolls below the caret in one tab, browses another tab and returns with typewriter mode off
- **THEN** the first tab shows the same portion of the document and keeps the caret at its prior source offset
- **AND** returning to the second tab restores its own position

#### Scenario: Continue editing after switching tabs
- **WHEN** the user edits partway through a document and switches away and back with typewriter mode off
- **THEN** the same editing location is visible and typing continues at the retained source selection
- **AND** the switch itself leaves text, version, dirty state and history unchanged

#### Scenario: Replaced content has no inherited viewport
- **WHEN** a tab's document is replaced before its dormant viewport is restored
- **THEN** the replacement opens without applying the previous document's position
