# html-table-rendering

## Purpose

Render raw HTML `<table>` blocks embedded in Markdown as visual tables in preview, Read mode, and Visual Edit, including cells that span rows or columns, instead of flattening cell text into a single run.

## Requirements

### Requirement: CRLF cover-sheet HTML tables still render as one grid

A raw HTML `<table>` that occupies one CommonMark HTML block in the source (no blank line between tags) SHALL parse and render as a single visual table grid in Split Preview, Read mode, and Visual Edit even when the file uses CRLF line endings. Cell text from distinct `<td>`/`<th>` elements SHALL NOT concatenate into one run. Visual Edit SHALL map that table to one HTML visual block, not one card per source line.

#### Scenario: Cover-sheet label and value stay split on CRLF source

- **WHEN** the document is the cover-sheet table with a left `rowspan` strut, a right `rowspan` strut, and a body row `<td>文档版本</td><td colspan="2">01</td>`, stored with CRLF between `<tr>` lines and no blank lines
- **THEN** Split Preview, Read mode, and Visual Edit render `文档版本` and `01` in two distinct columns of the same row
- **AND** the strings are not presented as a concatenated run such as `文档版本01`
- **AND** Visual Edit does not show a separate bordered HTML card per table row

#### Scenario: Cover-sheet grid on LF source is unchanged

- **WHEN** the same cover-sheet markup uses LF line endings
- **THEN** it still renders as one table grid with `文档版本` and `01` in different columns

### Requirement: HTML cell inline formatting parity

HTML table cells SHALL preserve the same supported inline HTML styles, colors, links, scripts and explicit breaks as ordinary HTML content. Cell boundaries SHALL prevent unclosed styling or link state from leaking into the next cell, while rowspan/colspan and source-preserving HTML editing remain intact.

#### Scenario: Rich HTML cell retains its styles

- **WHEN** a cell contains colored, underlined, highlighted, scripted or linked text and repeated br elements
- **THEN** all rendered modes preserve each style and break inside that cell

#### Scenario: Adjacent cells do not inherit malformed inline state

- **WHEN** one cell ends with an unclosed inline style or link
- **THEN** the following cell starts with its own default inline state

### Requirement: Raw HTML tables render as visual tables

The editor SHALL detect a raw HTML `<table>...</table>` block in the document and render it in Split Preview, Read mode, **and Visual Edit** as a visual grid with the same borders, header emphasis, and padding as GFM pipe tables, rather than flattening its cell text into a single inline run. The rendered table SHALL be read-only in Split Preview, Read mode, and Visual Edit and SHALL NOT mutate the document text on interaction. In Visual Edit, an HTML block SHALL be rendered through the same HTML-parts pipeline as the preview (so tables, text, and images appear) rather than as a verbatim raw-source box.

Supported row-organizing elements: `<table>`, `<thead>`, `<tbody>`, `<tfoot>`, `<tr>`. Supported cell elements: `<th>` (header cell, bold/emphasized) and `<td>` (body cell). Unknown nested elements inside a cell SHALL have their inline text content rendered as the cell's text.

#### Scenario: Basic HTML table renders as a grid

- **WHEN** the document contains a raw HTML `<table>` with one header row and one body row
- **THEN** Split Preview, Read mode, and Visual Edit render it as a bordered visual table
- **AND** header cells (`<th>`) appear visually distinct from body cells (`<td>`)

#### Scenario: HTML table is read-only in preview and Visual Edit

- **WHEN** a raw HTML table is rendered in Split Preview, Read mode, or Visual Edit
- **THEN** the table has no editable cells, editing header, or add, delete, or move row/column controls
- **AND** interacting with the table does not mutate the document text

#### Scenario: Visual Edit renders HTML blocks instead of raw source

- **WHEN** a document in Visual Edit contains a raw HTML `<table>` (or any HTML block that yields rendered parts)
- **THEN** Visual Edit shows the rendered table (and any rendered text/image parts) rather than a verbatim source-text box
- **AND** the block remains read-only (no source-editing affordances on the rendered view)

#### Scenario: Inline formatting renders inside HTML table cells

- **WHEN** an HTML table cell contains inline markup such as `**bold**`, `*italic*`, `` `code` ``, or `[text](url)` (parsed by the same inline pipeline as the rest of the document)
- **THEN** Split Preview, Read mode, and Visual Edit render that markup as styled text rather than literal source characters

### Requirement: Rowspan and colspan expand the grid

The editor SHALL read the `rowspan` and `colspan` attributes on `<th>` and `<td>` elements (defaulting each to `1` when absent or unparseable) and expand the rendered grid so a spanning cell occupies the corresponding number of rows and/or columns. A cell with `rowspan="N"` SHALL visually span N consecutive rows in its column, and a cell with `colspan="M"` SHALL visually span M consecutive columns in its row. Overlapping or out-of-range spans SHALL be clamped to the table bounds rather than causing a crash or an empty render.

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

### Requirement: Malformed HTML tables fall back safely

When a raw HTML `<table>` block is malformed (unclosed tags, mismatched nesting, or a structure that cannot be resolved into a grid), the editor SHALL fall back to the existing flattened-text rendering for that block instead of panicking, producing an empty preview, or dropping the content.

#### Scenario: Unclosed table tags fall back to flattened text

- **WHEN** the document contains a raw HTML `<table>` with unbalanced or unclosed row/cell tags that cannot be resolved into a grid
- **THEN** the preview renders the block's text content using the existing HTML-block flattener behavior
- **AND** the editor does not panic or render an empty block

### Requirement: HTML tables are cached per document version

Parsing an HTML table into a grid SHALL be part of the per-document-version derived preview state computed once per version and shared via `Arc`, consistent with the existing `PreviewBlock::Html` flattening. The editor SHALL NOT reparse an HTML table on every keystroke; it SHALL reuse the cached result until the document version changes.

#### Scenario: Editing outside a table does not reparse it

- **WHEN** the user types in a paragraph that is not inside an HTML table block
- **THEN** the previously computed HTML table preview for an unchanged table block is reused from the per-version cache
- **AND** the table is not reparsed

### Requirement: Raw-text boundaries in HTML tables
HTML table discovery and cell rendering SHALL ignore all markup and text inside script and style elements.

#### Scenario: Hidden table before a real grid
- **WHEN** a script contains table markup before a visible table
- **THEN** the visible table alone produces a grid

#### Scenario: Hidden cell contents
- **WHEN** a cell contains style or script text with apparent cell endings and image tags
- **THEN** its visible contents and actual cell structure remain intact without hidden images
