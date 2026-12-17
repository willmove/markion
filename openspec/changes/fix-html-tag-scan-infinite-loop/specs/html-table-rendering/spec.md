## MODIFIED Requirements

### Requirement: Malformed HTML tables fall back safely

When a raw HTML `<table>` block is malformed (unclosed tags, mismatched nesting, a fragment that ends inside a tag, or a structure that cannot be resolved into a grid), the editor SHALL fall back to the existing flattened-text rendering for that block instead of panicking, producing an empty preview, dropping the content, or stalling derivation.

#### Scenario: Unclosed table tags fall back to flattened text

- **WHEN** the document contains a raw HTML `<table>` with unbalanced or unclosed row/cell tags that cannot be resolved into a grid
- **THEN** the preview renders the block's text content using the existing HTML-block flattener behavior
- **AND** the editor does not panic or render an empty block

#### Scenario: Table fragment ending inside a tag does not stall

- **WHEN** a raw HTML table fragment ends in the middle of a tag, such as a trailing `<td` with no closing `>`
- **THEN** grid parsing completes and the block falls back to the existing flattened-text rendering
- **AND** derivation does not loop or leave the editing surface unresponsive