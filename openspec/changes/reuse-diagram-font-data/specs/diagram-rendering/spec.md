## ADDED Requirements

### Requirement: Diagram text shaping reuses selected font data

Diagram rasterization SHALL share the bytes of selected system font files across text shaping and outlining during one render, subject to a fixed memory budget. Fonts beyond that budget SHALL continue to render through the ordinary file-backed path. The same font face and collection index SHALL be used for each label.

#### Scenario: Multiple diagram labels share a file-backed font

- **WHEN** a diagram uses the same primary or fallback font in several labels
- **THEN** shaping and outlining reuse the captured bytes of that file within the budget
- **AND** the raster matches the result produced by the ordinary file-backed font path
