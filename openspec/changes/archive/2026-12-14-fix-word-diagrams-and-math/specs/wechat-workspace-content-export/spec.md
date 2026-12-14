## ADDED Requirements

### Requirement: Save as Word preserves diagram and formula layout
The browser Word export SHALL embed diagrams and typeset formulas from the selected themed snapshot as self-contained Word-compatible images with proportional dimensions. Inline formulas SHALL remain with their prose. A failure SHALL preserve readable source in place.

#### Scenario: Download during rendering
- **WHEN** the user immediately saves a document containing a Mermaid diagram, an inline formula and a display fraction as Word
- **THEN** the package contains the three visual results for the captured edit without external renderer dependencies or temporary session references

#### Scenario: Invalid content remains in the document
- **WHEN** one expression cannot be rendered
- **THEN** the downloaded article contains its source and still includes the other rendered content
