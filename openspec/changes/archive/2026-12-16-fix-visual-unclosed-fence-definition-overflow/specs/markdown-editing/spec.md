## ADDED Requirements

### Requirement: Document definitions stay outside Visual Edit code payloads

Visual Edit SHALL open documents containing document-scoped footnote or link definitions followed by an unclosed fence without crashing. The code block SHALL expose only authored payload through the end of the block. Its editable ranges SHALL remain within the block at UTF-8 character boundaries.

#### Scenario: Empty footnote definition followed by an open fence

- **WHEN** a user opens a document containing an empty footnote definition, a three-backtick opening fence on the next line and a final x without a newline
- **THEN** the code editor contains exactly the single x and its payload ends at the document end

#### Scenario: Prose references and an unfinished multilingual code example

- **WHEN** a document contains resolved prose references and ends with an unclosed code fence containing Chinese text
- **THEN** the references remain navigable in prose
- **AND** the code payload preserves the original characters and line endings without any appended definitions

#### Scenario: An unfinished fence shares a footnote with a link

- **WHEN** a footnote contains a reference-style link followed by an unfinished nested fence
- **THEN** the link retains its document-scoped destination and the fence ends at the authored payload
