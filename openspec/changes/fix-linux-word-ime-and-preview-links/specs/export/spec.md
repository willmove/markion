## ADDED Requirements

### Requirement: Repeated DOCX footnote cross-references
The built-in DOCX writer SHALL emit one native reference per referenced footnote definition. Later uses SHALL point to the first mark and supply its superscript number for readers that do not refresh fields.

#### Scenario: A reader numbers the first two uses of the same note
- **WHEN** a document cites B, B, A in that order, defines A before B and also contains ordinary superscript text
- **THEN** with or without a cover the visible citations are 1, 1, 2 and the note bodies are B then A
- **AND** no third native mark, empty note or conversion of ordinary superscripts to notes occurs
