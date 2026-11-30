## ADDED Requirements

### Requirement: Linux emphasis preserves fallback glyph coverage
When a Linux rendered text span requests italic or oblique and the primary font lacks some of its glyphs, the text system SHALL use an available face covering those glyphs, including upright faces. It SHALL synthesize a slant when the face is upright and keep slanted and upright glyphs distinct in the raster cache.

#### Scenario: HTML emphasis contains Chinese text
- **WHEN** Read mode, Split Preview or Visual Edit on Linux renders `<em>斜体补充</em>` with a Latin primary font and an installed upright Chinese fallback font
- **THEN** every Chinese character is visible and slanted
- **AND** adjacent bold, underlined and struck-through spans retain their formatting

#### Scenario: Latin and Chinese share an emphasis span
- **WHEN** a Linux styled span contains both Latin and Chinese text and only the Latin primary face has a native italic variant
- **THEN** the Latin glyphs use the native italic face and the fallback Chinese glyphs are slanted
- **AND** text layout preserves the source byte indices for both scripts
