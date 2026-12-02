## ADDED Requirements

### Requirement: Cold diagram renders bound font fallback and grid routing work

The diagram rasterizer SHALL reuse font character coverage across labels within a render under an explicit memory bound. Font selection SHALL preserve the fallback order, glyph coverage, and exclusions for fonts already tried. The Mermaid backend SHALL bound grid routing work and use its existing obstacle-aware routing when a grid or search exceeds that budget. The resulting diagram SHALL retain its nodes, connections, authored labels, and intrinsic aspect ratio in both the preview and enlargement dialog.

#### Scenario: Many labels require font fallback

- **WHEN** a diagram includes labels in multiple scripts and several glyphs need the same fallback font
- **THEN** supported glyphs are displayed with the existing font selection behavior
- **AND** fallback checks reuse character coverage within the font lookup budget

#### Scenario: A large flowchart exceeds the grid routing budget

- **WHEN** a complex flowchart would build an oversized routing grid or exhaust its search budget
- **THEN** the renderer uses its alternate routes and emits the complete sanitized diagram
- **AND** the fitted diagram can still be enlarged at its intrinsic size
