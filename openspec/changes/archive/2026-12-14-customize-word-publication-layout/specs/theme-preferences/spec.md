## ADDED Requirements

### Requirement: Word layout preferences

Preferences SHALL expose Standard, Report and Compact built-in Word presets, font and size, line and paragraph spacing, first-line indentation, cover and local artwork, navigation, page numbering, landscape diagrams, table styling, repeated headers and horizontal and vertical cell padding. Changes SHALL persist independently of editor typography and Pandoc reference documents.

#### Scenario: Personalize a report
- **WHEN** a user selects Report, changes cell padding and chooses a cover background
- **THEN** the chosen values apply to subsequent built-in exports and survive restarting the application

#### Scenario: Upgrade from an older configuration
- **WHEN** the saved preferences lack a Word layout
- **THEN** Standard is selected and existing page size, image and contents choices remain intact
