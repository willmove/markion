## ADDED Requirements

### Requirement: Built-in DOCX paragraph breaks, cell spacing and Windows text fonts

The built-in DOCX writer SHALL leave positive margins inside all four cell edges in Markdown and raw HTML tables, with equal left and right insets inside the existing table width. On Windows it SHALL use Microsoft YaHei for normal prose and table text, including Chinese and Latin characters. Code and editable equations SHALL retain their dedicated typography.

The writer SHALL preserve authored line breaks from the rich text preview as line breaks in the Word paragraph.

#### Scenario: A quote has multiple lines of metadata
- **WHEN** the user exports a quoted paragraph with bold labels separated by authored line breaks
- **THEN** the lines remain distinct inside the same Word quote and retain their inline styles

#### Scenario: Text stays clear of the cell borders
- **WHEN** the writer exports a pipe table with aligned columns and an HTML table
- **THEN** both headers and data cells have equal left and right margins and balanced vertical spacing
- **AND** the pipe table retains the column alignments and fits the text column

#### Scenario: Mixed Chinese and English text on Windows
- **WHEN** the built-in writer exports Chinese prose, Latin text, a table, code and a supported formula on Windows
- **THEN** the body and table use Microsoft YaHei, code retains a monospace font and the equation remains editable
