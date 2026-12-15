## ADDED Requirements

### Requirement: Local Word layout controls and consistent native documents

Save as Word SHALL create native OOXML from the sanitized article with or without equations. Browser-local settings SHALL allow theme defaults or overrides for body font, size, spacing, indentation, cover artwork and text, navigation, page fields, wide diagrams, table headers and cell margins. The export SHALL preserve theme accents, editable lists, equations and heading styles. It SHALL omit publishing-only direction marks and render Markdown alert labels as themed notices.

#### Scenario: A themed article with a technical cover
- **WHEN** the user selects a local cover image or a DOCX with a full-page cover picture, sets the title and saves Word
- **THEN** the artwork and editable title appear on a separate cover without importing other document parts, changing the preview or transmitting the file

#### Scenario: Consistent pagination
- **WHEN** an article with tables, alerts and diagrams is saved before and after adding an equation
- **THEN** both documents use the same native styles, table layout and orientation rules and the later document includes editable math

#### Scenario: Saved content stays isolated
- **WHEN** a user changes settings while an export is running
- **THEN** the export uses its original snapshot and no session references or local paths are written
