## ADDED Requirements

### Requirement: Raw-text elements in HTML previews
Shared HTML block previews SHALL omit script and style bodies from text, styling, image references and preview-based exports. Authored source SHALL remain editable. In Visual Edit, an HTML block whose only content is a skipped raw-text body SHALL present an editable row and source toggle without exposing that body until the source is revealed.

#### Scenario: Matching closing tag
- **WHEN** a complete script or style opener with optional attributes precedes markup-like body text and a matching case-insensitive closing tag
- **THEN** only surrounding visible content contributes to preview and derived output

#### Scenario: Invalid or absent closing tag
- **WHEN** the body contains a longer closing name or no valid matching closing tag
- **THEN** suppression continues until the first valid matching close or the end of the HTML fragment

#### Scenario: Hidden-only block remains editable
- **WHEN** a Visual Edit HTML block contains only a script or style body
- **THEN** its collapsed presentation does not expose the body
- **AND** the user can reveal and edit the authored source

## MODIFIED Requirements

### Requirement: Visual Edit renders content-free HTML markers as compact rows
A content-free HTML marker — an HTML-only paragraph or block whose tags carry no visible text and which contains no skipped script or style raw-text body (for example a bookmark anchor `<a id="english"></a>` or an empty container) — SHALL be owned by the HTML block path rather than dropped into an unsupported source island, and Visual Edit SHALL present it as a single compact source line styled as muted monospace text WITHOUT the source-island chrome (border, background, padding) or block margins that content-bearing HTML blocks use. Authored `<br>` line breaks count as visible content — a run of only breaks keeps the ordinary paragraph path that paints their empty lines. The compact row SHALL remain fully editable: pointer placement, caret painting, IME composition, and text input SHALL work through the same payload-field source projection, and adding visible content SHALL restore the ordinary presentation (styled paragraph for inline HTML with text, bordered HTML presentation for blocks) on the next parse. Authored blank lines around the marker SHALL keep their ordinary whitespace-row presentation.

#### Scenario: Bookmark anchor above a heading
- **WHEN** the document contains `<a id="english"></a>` followed by a blank line and a heading, and the caret is placed on the marker row or elsewhere
- **THEN** the marker occupies one slim source line with no extra vertical whitespace beyond that line and the authored blank lines
- **AND** placing the caret in the row, typing, and undo operate on the anchor's canonical source bytes

#### Scenario: Content-bearing HTML keeps its presentation
- **WHEN** the same position holds HTML with visible content — text inside style tags (`<b>bold</b>`), a labeled link anchor, or a block that flattens to text, an image, or a table
- **THEN** it keeps its existing presentation: inline-styled prose for HTML with text, and the bordered HTML block layout otherwise

### Requirement: HTML tables inside wrappers still render as grids
`html_preview_parts` SHALL resolve a `<table>` that appears outside script and style raw-text bodies anywhere inside a raw HTML block, not only when the block's trimmed text starts with `<table`. Prefix and suffix HTML SHALL remain as text/image parts. Nested tables that cannot be gridded SHALL flatten rather than panic.

#### Scenario: Centered wrapper around a table
- **WHEN** a raw HTML block is `<div align="center"><table><tr><td>A</td></tr></table></div>`
- **THEN** the preview and Visual Edit show a visual table grid containing `A`
- **AND** the table is not flattened to a single text run

#### Scenario: Caption after a table is kept
- **WHEN** a raw HTML block is `<table><tr><td>A</td></tr></table><p>caption</p>`
- **THEN** the parts include a table grid followed by a text part containing `caption`
