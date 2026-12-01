## MODIFIED Requirements

### Requirement: Document tabs visually connect the selection to the workspace
In both Compact and Standard layouts, adjacent document tabs SHALL meet edge to edge without a fixed horizontal gap. The selected document tab SHALL have rounded upper corners and outward-curving lower corners that meet the strip divider. The divider SHALL stop under the visible part of the selected tab. Inactive tabs SHALL rest without individual outlines and show a rounded highlight on hover. The close control SHALL have its own hover feedback. Tab fills, outlines, labels and hover states SHALL use the active theme and respect the Compact backdrop preference.

#### Scenario: A hovered tab sits directly beside the selected tab
- **WHEN** the pointer hovers over a tab next to the selected tab in either interface layout
- **THEN** the straight sides of the selected tab and the hover fill meet at their shared edge
- **AND** the selected tab retains its rounded corners and lower curves

#### Scenario: Selecting a different document moves the connected shape
- **WHEN** the user selects another document tab in either interface layout
- **THEN** the rounded, connected shape and the divider opening follow the selected tab
- **AND** the previously selected tab returns to the inactive appearance

#### Scenario: Scrolling the selected tab beyond the strip edge clips the decoration
- **WHEN** the selected tab is partly visible or fully outside the horizontally scrolled strip
- **THEN** the divider opening matches only the portion of the selected tab inside the strip
- **AND** the pinned controls remain clear of the tab decoration

#### Scenario: Tab styling follows the current theme
- **WHEN** the user changes the theme or Compact backdrop preference
- **THEN** the selected tab, inactive tabs and hover feedback use the resulting palette and backdrop treatment
