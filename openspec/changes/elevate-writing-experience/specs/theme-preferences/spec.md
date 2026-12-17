## MODIFIED Requirements

### Requirement: Document typography preferences SHALL persist safely

The editor SHALL persist source font size as `editor_font_size`, rendered font size as `rendered_font_size`, and rendered paragraph spacing as `paragraph_spacing` in `config.toml`, with defaults of 14px, 16px, and 12px respectively. Font sizes SHALL normalize to 10–32px inclusive and paragraph spacing SHALL normalize to 0–32px inclusive. The editor SHALL additionally persist optional font-family preferences as string keys `editor_font_family`, `rendered_font_family`, and `code_font_family` in `config.toml`; each key SHALL be optional, an absent, empty, or whitespace-only value SHALL mean "follow the active theme, then the built-in default", and a present value SHALL be persisted and reloaded verbatim without validating it against the set of installed fonts. Missing or non-numeric size/spacing fields SHALL use their defaults, numeric out-of-range fields SHALL clamp to the nearest bound, and reset SHALL restore all three size/spacing defaults and clear all three font-family preferences to the follow-theme state.

#### Scenario: Typography values round-trip

- **WHEN** preferences containing `editor_font_size = 18`, `rendered_font_size = 20`, and `paragraph_spacing = 16` are saved and reloaded
- **THEN** all three values are restored exactly and reflected by the Preferences controls

#### Scenario: Older config uses current defaults

- **WHEN** an existing `config.toml` omits all typography fields
- **THEN** the editor starts with 14px source text, 16px rendered body text, and 12px rendered paragraph spacing

#### Scenario: Invalid and out-of-range values are safe

- **WHEN** typography fields are non-numeric or outside their supported ranges
- **THEN** non-numeric values use defaults and numeric values clamp to their nearest supported bound
- **AND** the preferences file does not prevent the editor from starting

#### Scenario: Font-family preferences round-trip verbatim

- **WHEN** `config.toml` contains `editor_font_family = "Cascadia Code"` and `rendered_font_family = "Source Serif 4"` and preferences are saved and reloaded
- **THEN** both values are restored exactly and apply to their document planes

#### Scenario: Absent font-family keys follow the theme

- **WHEN** `config.toml` omits all three font-family keys or contains an empty value for one
- **THEN** the corresponding slot resolves from the active theme's `[fonts]` contribution, if any, and otherwise from the built-in default

#### Scenario: Reset restores typography defaults and clears font choices

- **WHEN** the user resets preferences after changing typography and font families
- **THEN** Source font size returns to 14px, Reading font size returns to 16px, and Paragraph spacing returns to 12px
- **AND** all three font-family preferences clear to the follow-theme state
- **AND** visible document surfaces reflow to those defaults

#### Scenario: Preferences summary includes typography

- **WHEN** the user opens the preferences summary
- **THEN** it reports the current source font size, rendered font size, and paragraph spacing using localized labels and pixel values
