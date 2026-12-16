## ADDED Requirements

### Requirement: Keyboard navigation overlay
The editor SHALL provide localized Quick Open with an independent composition-aware input, keyboard selection, visible focus and scrollable results. The `>` prefix SHALL list menu commands with effective key labels and respect action availability. The overlay SHALL preserve underlying edits, selection and focus on cancellation.

#### Scenario: Run an existing command
- **WHEN** the writer filters commands, selects an available command and confirms
- **THEN** Quick Open closes and the corresponding application action runs once

#### Scenario: Composition and cancellation
- **WHEN** the user composes Chinese text, dismisses candidates and cancels navigation
- **THEN** composition has priority over navigation keys and cancellation restores the previous focus without editing the source
