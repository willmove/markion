## ADDED Requirements

### Requirement: Rendered reading preferences

The editor SHALL offer an automatic code palette, a compact spacing shortcut, optional Visual Edit source references and optional Read outline tracking.

#### Scenario: Follow application theme

- **WHEN** the automatic palette is selected
- **THEN** code follows application colors and stored explicit light or dark choices remain independently selectable

#### Scenario: Compact spacing and reading aids

- **WHEN** the user chooses compact spacing and enables source references and reading tracking
- **THEN** the spacing values and switches persist and the spacing remains manually adjustable
- **AND** Visual Edit shows source line references for prose blocks and individual visible code lines without numbering soft wraps or changing Markdown
