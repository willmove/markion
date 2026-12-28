## ADDED Requirements

### Requirement: Mermaid source examples in code fences

Markion SHALL recognize and advertise `mmd` and `mermaid-source` as ordinary code languages. Matching SHALL use the first info token, ignoring ASCII case. Visual Edit, Split Preview and Read SHALL highlight these blocks like standalone Mermaid files, preserving whitespace and literal inner fences. These blocks SHALL remain code for copy and export.

#### Scenario: Display Mermaid without a diagram

- **WHEN** an author labels a code fence `mmd` or `Mermaid-Source`
- **THEN** Mermaid keywords, directions, quoted text, numbers and comments receive theme-based syntax colors
- **AND** the block displays source without requesting a diagram

#### Scenario: Teach the complete Markdown example

- **WHEN** a four-backtick `mmd` block encloses a three-backtick `mermaid` block
- **THEN** both inner fence lines remain visible and copyable together with the highlighted body
- **AND** the outer fence stays outside the payload

#### Scenario: Preserve unlabelled examples

- **WHEN** an unlabelled code block contains a literal Mermaid example
- **THEN** the block remains plain code
