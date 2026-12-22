## ADDED Requirements

### Requirement: Raw-text boundaries in HTML tables
HTML table discovery and cell rendering SHALL ignore all markup and text inside script and style elements.

#### Scenario: Hidden table before a real grid
- **WHEN** a script contains table markup before a visible table
- **THEN** the visible table alone produces a grid

#### Scenario: Hidden cell contents
- **WHEN** a cell contains style or script text with apparent cell endings and image tags
- **THEN** its visible contents and actual cell structure remain intact without hidden images
