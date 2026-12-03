## ADDED Requirements

### Requirement: Compact tab strip trailing space supports window dragging

In Compact layout with client-side window decorations, a left-button press in the unused space between the last visible tab and the pinned controls SHALL request a window move if the pointer crosses the existing window-drag threshold. A click sequence within the threshold SHALL retain the tab strip's double-click behavior.

#### Scenario: Drag the empty trailing space
- **WHEN** the user presses in the empty trailing space and moves past the drag threshold, including across the edge of the strip
- **THEN** Markion requests a window move without creating a tab

#### Scenario: Dragging and tab controls have separate press targets
- **WHEN** the user presses on a tab, its close button, a pinned action, or a toolbar or window-control button
- **THEN** that press does not initiate a window move through the tab strip

#### Scenario: Tabs fill the strip
- **WHEN** the strip has no trailing space because its tabs overflow
- **THEN** the dedicated Compact window-drag gap is still available
