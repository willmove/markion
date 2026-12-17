## ADDED Requirements

### Requirement: Table resolution inside one raw HTML block stays linear

Resolving every `<table>` inside one raw HTML block SHALL cost work bounded by the block length plus the number of resolved tables. The scan for the next table start SHALL NOT copy or lowercase the remaining fragment once per resolved table, so a block holding hundreds of small tables does not derive quadratically. Placing a cell SHALL NOT rescan the row it is appended to, so one row holding thousands of cells stays linear in cell count. Table parts, prefix and suffix text parts, and image parts SHALL stay identical to the previous result.

#### Scenario: Hundreds of tables in one block

- **WHEN** one raw HTML block contains hundreds of small tables
- **THEN** every table resolves to its own grid part
- **AND** the scan work stays bounded by the block length

#### Scenario: One row holding many cells stays linear

- **WHEN** a single table row holds thousands of cells
- **THEN** grid placement costs work bounded by the cell count
- **AND** every cell keeps the column position it had before

#### Scenario: Wrapper text around tables is preserved

- **WHEN** a raw HTML block wraps tables in prefix and suffix markup
- **THEN** prefix and suffix HTML still become text or image parts
- **AND** the tables still become grid parts
