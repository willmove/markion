## MODIFIED Requirements

### Requirement: DOCX embeds rendered Mermaid diagrams

Desktop DOCX export SHALL place supported Mermaid fences in document order as self-contained, proportionally sized diagrams when embedding is enabled. The built-in writer SHALL provide native editable Word shapes, text and lines for representable flowcharts, sequence diagrams, class diagrams, state diagrams and ER diagrams. It SHALL preserve graph endpoint connections where supported by Word and retain the meaning of edge labels and relationship markers.

The built-in writer SHALL include sanitized SVG and PNG representations for compatibility. Readers SHALL be offered one drawing at each location. Diagrams outside the native mapping SHALL use the vector picture with bitmap fallback. A renderer failure or the text-only image policy SHALL retain readable diagram source. Other code fences SHALL keep their code formatting.

#### Scenario: Diagram in a document with code
- **WHEN** Markdown contains a valid Mermaid flowchart and a Rust fence
- **THEN** Word shows the diagram and Rust code in order

#### Scenario: Edit a diagram in Word
- **WHEN** an author opens a built-in export containing examples of all five supported diagram families in desktop Word
- **THEN** they can move shapes, edit text and adjust connectors, save the document and reopen their edits
- **AND** Markion leaves the source and versioned preview caches unchanged

#### Scenario: Compatible diagram display
- **WHEN** a reader cannot display the native canvas or a diagram has no native mapping
- **THEN** the document supplies a local SVG with a PNG backup at the same size, without duplicating the figure or its caption

#### Scenario: Unavailable diagram
- **WHEN** one Mermaid diagram is invalid or image embedding is disabled
- **THEN** Word contains its source and the rest of the export succeeds
