## ADDED Requirements

### Requirement: Visual Edit permits scoped list formatting

The block menus SHALL expose bullet, numbering and task conversions for list items with an exact source prefix and subtree, including nested items and parents with descendants. Conversions SHALL retain authored text and inline markup, adjust only indentation needed to retain the subtree, and create one canonical Undo entry. Unavailable commands SHALL be described by their applicability to the current block. Existing stale-target and exact-range validation SHALL protect document mutations.

#### Scenario: A parent or nested item changes list style

- **WHEN** the user chooses a supported list style for an exactly mapped list item
- **THEN** the item adopts the chosen marker and retains its text, descendants and original position
- **AND** Undo restores the original Markdown and selection

### Requirement: Placing a block at its current boundary is a no-op

Dropping a valid source unit at either boundary of its current position SHALL leave source, version and undo history intact and finish without a block-edit warning.

#### Scenario: An adjacent drop keeps the existing order

- **WHEN** the user drops an item before its immediate successor or after its immediate predecessor
- **THEN** the existing order is preserved without an edit error
