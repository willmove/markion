## ADDED Requirements

### Requirement: Reversible long-form typography preview
Appearance SHALL offer an opt-in mixed-script preview with adjustable body size, line spacing, paragraph gap and line measure. A long-form preset SHALL start at 16 logical pixels, approximately 27 pixels of leading, a 12 pixel gap and a 44 em measure. Dismissing the preview without applying SHALL preserve saved settings.

#### Scenario: Try and discard a style
- **WHEN** the writer modifies the preset and cancels or closes Preferences
- **THEN** the sample has reflected the changes and existing preferences, Markdown bytes, selection, history and derived caches remain unchanged

#### Scenario: Apply a measure
- **WHEN** the writer applies the style and restarts
- **THEN** the rendered typography and measure persist, narrow panes shrink to fit and the source font size and interface zoom retain their previous values
