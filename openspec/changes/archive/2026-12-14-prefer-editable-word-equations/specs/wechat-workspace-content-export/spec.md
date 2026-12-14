## MODIFIED Requirements

### Requirement: Save as Word preserves diagram and formula layout
The browser Word export SHALL write supported equations as editable native Office Math in the main document, including scripts, fractions, radicals, large operators, limits, accents, styled symbols, matrices, cases and multiline equations. Inline formulas SHALL remain with their prose. Display math SHALL have a dedicated centered layout. Only an expression that cannot be faithfully converted SHALL use a high-resolution image, retaining readable source if rendering also fails. Diagrams SHALL remain self-contained proportional images. Conversion SHALL stay offline in the browser and preserve the captured themed article and its safe resource policy.

#### Scenario: Download during rendering
- **WHEN** the user immediately saves a document containing a Mermaid diagram, an inline formula and a display fraction as Word
- **THEN** the captured document contains one diagram image and two editable equations without external renderer dependencies or temporary session references

#### Scenario: Invalid content remains in the document
- **WHEN** one expression cannot be rendered
- **THEN** the downloaded article contains its source and still includes the other rendered content

#### Scenario: Editable equations and images coexist
- **WHEN** the themed article contains equations inside text and tables, a fenced matrix, a supported drawing-only formula and an image
- **THEN** the supported equations are native structures without duplicate pictures, the drawing-only expression uses an embedded image, and the surrounding article keeps its formatting and order
