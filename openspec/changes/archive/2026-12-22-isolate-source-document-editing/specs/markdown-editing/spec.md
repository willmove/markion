## ADDED Requirements

### Requirement: Source-only editing isolation
Data and Code tabs SHALL use source editing semantics for input, caret movement, completion and editing commands under every stored Markdown view preference. These operations SHALL leave Markdown derivation caches cold on an initially cold source document.

#### Scenario: Literal source punctuation and navigation
- **WHEN** a user types a colon, slash or ideographic comma, moves the caret or presses Enter in a source-only tab
- **THEN** the tab keeps source selection and literal input without Markdown menus, list continuation or Visual block queries

#### Scenario: Markdown controls across tab changes
- **WHEN** the user switches from Markdown to source-only content and invokes a Markdown formatting or link action
- **THEN** the source remains unchanged and no document overlay opens
- **AND** returning to Markdown restores the previous view and normal completion behavior
