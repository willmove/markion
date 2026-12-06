## ADDED Requirements

### Requirement: Blockquote-nested fenced code blocks remain inside their blockquote
When a fenced code or math block is authored inside a Markdown blockquote, preview, export, and Visual Edit SHALL preserve its blockquote container membership. Visual Edit SHALL parse its quote-prefixed opening and closing fences cleanly, hide per-line quote prefixes in the highlighted code surface, and preserve quote prefixes in canonical Markdown when editing.

#### Scenario: Quoted fenced Python block renders cleanly inside blockquote
- **WHEN** a document contains a blockquote with a fenced `python` block whose lines begin with `> `
- **THEN** preview and Visual Edit present the code block inside the blockquote without leaking `> ` or closing fence markers into the code body
- **AND** editing or inserting newlines in Visual Edit maintains the blockquote prefix in canonical Markdown

### Requirement: Multiline list items render indented continuation images in Visual Edit
When a list item contains a continuation paragraph with a Markdown image indented beneath its list marker, Visual Edit SHALL parse the list item with its list-marker container context intact so the continuation image renders as an inline image atom rather than raw Markdown text.

#### Scenario: Nested list item image renders as an inline image in Visual Edit
- **WHEN** a nested list item contains text followed by a blank line and an indented Markdown image aligned with the item's content column
- **THEN** Visual Edit produces an inline image run for that image instead of treating the indented line as literal code text
