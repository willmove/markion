## MODIFIED Requirements

### Requirement: Rowspan and colspan expand the grid

The editor SHALL read the `rowspan` and `colspan` attributes on `<th>` and `<td>` elements (defaulting each to `1` when absent or unparseable) and expand the rendered grid so a spanning cell occupies the corresponding number of rows and/or columns. A cell with `rowspan="N"` SHALL visually span N consecutive rows in its column, and a cell with `colspan="M"` SHALL visually span M consecutive columns in its row. Overlapping or out-of-range spans SHALL be clamped to the table bounds rather than causing a crash or an empty render. A declared span larger than the supported maximum (1000 rows and 1000 columns) SHALL be clamped to that maximum before any per-column or per-row state is allocated for it, span arithmetic SHALL NOT overflow, and rendered grid placement SHALL stay inside positive bounded grid lines for any declared value.

#### Scenario: rowspan repeats a cell down its column

- **WHEN** the document contains an HTML table where a `<td>` declares `rowspan="3"`
- **THEN** the rendered grid places that cell's content in a single cell that visually spans three rows
- **AND** the following rows have their remaining cells shifted into the correct columns

#### Scenario: colspan widens a cell across columns

- **WHEN** the document contains an HTML table where a `<td>` or `<th>` declares `colspan="2"`
- **THEN** the rendered grid places that cell's content in a single cell that visually spans two columns
- **AND** the row's subsequent cells align to the columns after the span

#### Scenario: Combined rowspan and colspan

- **WHEN** the document contains an HTML table where a single cell declares both `rowspan="2"` and `colspan="2"`
- **THEN** the rendered grid places that cell's content in a single cell spanning two rows and two columns

#### Scenario: Invalid span values fall back to single cell

- **WHEN** a `rowspan` or `colspan` attribute holds a non-numeric, zero, or negative value
- **THEN** the attribute is treated as `1` and the cell occupies a single row and/or column

#### Scenario: Out-of-range span values are clamped before allocation

- **WHEN** a `rowspan` or `colspan` attribute declares a value far beyond the table's real size, including values above the supported maximum or at the integer limit
- **THEN** the span is clamped to the supported maximum before grid state is allocated for it
- **AND** derivation completes without panicking, overflowing, or allocating per declared span
- **AND** rendered grid placement stays inside positive bounded grid lines
