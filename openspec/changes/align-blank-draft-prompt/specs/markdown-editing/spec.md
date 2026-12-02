## ADDED Requirements

### Requirement: Blank Visual Edit prompt follows the writing column
The localized blank-document prompt SHALL use the same Visual Edit column origin, top inset, font, and first-line height as an ordinary first paragraph. It SHALL follow the adaptive-width setting and the typewriter writing position. It SHALL remain outside document text and the examples action SHALL remain independently clickable.

#### Scenario: First text follows the blank prompt
- **WHEN** the user opens a blank Visual Edit document and begins typing ordinary paragraph text
- **THEN** the first line replaces the prompt in the same writing area
- **AND** the document contains only the authored text
