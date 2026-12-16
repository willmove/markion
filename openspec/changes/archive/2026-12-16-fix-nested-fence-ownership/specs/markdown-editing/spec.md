## ADDED Requirements

### Requirement: Nested fences have one source owner in quoted lists and footnotes

Read, Split Preview and Visual Edit SHALL present a quoted list item or a footnote's direct prose before its nested fenced code, with each marker and code body shown once. Visual Edit SHALL give the code its own editable, disjoint source range for both closed and unfinished fences. A footnote's marker and direct prose preceding the fence SHALL stay together with document-scoped links intact. Subsequent prose SHALL remain available in authored order.

#### Scenario: A quoted bullet shares its line with an opening fence

- **WHEN** a quoted list starts with a fence on the bullet line followed by a quoted payload
- **THEN** the quoted list row precedes the code editor and the prefix has a single owner
- **AND** adding a closing fence does not duplicate the marker or move it below the code

#### Scenario: A footnote includes a reference link and a nested fence

- **WHEN** a footnote includes a reference-style link followed by an indented fenced example
- **THEN** the link retains its destination and the example occurs only in the code block
- **AND** closing the fence and continuing the footnote keeps the following text after the example

#### Scenario: Editing a nested payload

- **WHEN** the user edits a nested code payload and saves, then undoes once and saves again
- **THEN** only the payload changes on the first save and the second restores the original bytes including line endings
