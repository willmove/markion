## ADDED Requirements

### Requirement: Highlight visible Mermaid diagram source

A `mermaid` fence SHALL continue to render as a diagram. Whenever the diagram's source is displayed in its Visual Edit payload editor or a rendered-mode fallback, it SHALL receive the same theme-based Mermaid syntax highlighting as standalone files. Highlighting SHALL preserve authored text, caret mapping, and the existing diagram visibility and caching behavior.

#### Scenario: Inspect a valid diagram

- **WHEN** the author expands the source of a rendered Mermaid diagram in Visual Edit
- **THEN** the editable source shows Mermaid syntax colors with the diagram still visible
- **AND** opening and closing the editor leaves the document and undo history unchanged

#### Scenario: Inspect pending or invalid source

- **WHEN** a pending or failed Mermaid diagram shows its source
- **THEN** the displayed source receives syntax highlighting even when it cannot be rendered as a diagram
- **AND** the loading or error message remains visible
