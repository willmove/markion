## ADDED Requirements

### Requirement: Multi-click selection remains stable until dragging starts
In Source and Visual Edit, a stationary pointer or minor jitter with the primary button held SHALL preserve the selected word or block. An intentional drag SHALL extend the selection normally, including when the pointer returns near the original press. Shift extension and single-click dragging SHALL remain available.

#### Scenario: Replace a word after incidental movement
- **WHEN** the user double-clicks inside "hello", the pointer moves slightly before release, and the user commits "HELLO" as a single replacement
- **THEN** only the whole word is replaced and one undo restores the original text

#### Scenario: Continue a deliberate drag
- **WHEN** the user drags past the click tolerance after a multi-click
- **THEN** selection follows the pointer until release

### Requirement: Saved documents follow relative Markdown links
Markion SHALL resolve a relative Markdown link from the containing document's directory, open or focus the target in the editor without discarding unsaved edits, and navigate to a requested heading when present. A missing destination SHALL report an open failure without passing the relative name to an external handler. Bundled drafts, same-document fragments and external URLs SHALL retain their navigation behavior.

#### Scenario: Open an index from a copied daily note
- **WHEN** the user follows the README.md link from a saved copy of the daily note
- **THEN** the editor displays the sibling index even when a different README.md is available elsewhere

#### Scenario: Follow a link to an open document
- **WHEN** a relative Markdown link refers to a heading in a document with unsaved changes
- **THEN** its existing tab is focused with its edits intact and the heading is reached

#### Scenario: Missing sibling document
- **WHEN** a relative Markdown link points to an absent file
- **THEN** the editor reports the failure and preserves the active document and its edits
