## ADDED Requirements

### Requirement: Continuous inline code decoration
Visual Edit, Read and the rendered pane of Split Preview SHALL display one inline code span with continuous shading and normal code glyph spacing across unused line break opportunities. The outer padding and rounding SHALL belong to the span edges. Rendering SHALL retain soft wrapping for long code and the original text mapping.

#### Scenario: A long identifier fits on one line
- **WHEN** a single long inline identifier with hyphens fits on one rendered line
- **THEN** the hyphens introduce no interior rounded edges, padding or visible background seams
- **AND** independently authored snippets separated by prose retain their own edges

#### Scenario: A command wraps in a narrow pane
- **WHEN** a long inline command wraps across lines
- **THEN** the wrapped fragments retain code styling and the text can be selected across the break without extra characters
