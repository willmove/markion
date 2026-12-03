# document-tab-bar

## Purpose

Defines how the document tab strip presents open tabs when they exceed the available horizontal space, so every tab stays reachable and readable: overflow scrolling, bounded tab widths with label truncation, active-tab auto-reveal, pinned strip actions, and hover tooltips that restore truncated information.

## Requirements

### Requirement: Every open tab remains reachable

When the combined width of open tabs exceeds the tab strip's available width, the strip SHALL scroll horizontally instead of clipping tabs out of view. Scrolling the mouse wheel or trackpad over the strip SHALL move it horizontally, and no scroll position SHALL leave a tab unreachable. When tabs close or the window resizes so that the content no longer overflows, the strip SHALL not remain scrolled past its content.

#### Scenario: Overflowing tabs are scrollable
- **WHEN** more tabs are open than fit in the tab strip's width
- **THEN** tabs beyond the visible area can be brought into view and clicked by scrolling the strip horizontally
- **AND** every open tab, including the leftmost and rightmost, can be made visible, selected, and closed

#### Scenario: Wheel over the strip scrolls horizontally
- **WHEN** the pointer is over the tab strip and the user scrolls a standard vertical mouse wheel
- **THEN** the strip scrolls horizontally in the wheel's direction without scrolling any content behind the strip

#### Scenario: Scroll position clamps when overflow disappears
- **WHEN** tabs are closed or the window widens so the strip's content fits without overflow
- **THEN** the strip is not left scrolled past its content and all remaining tabs are reachable without scrolling

### Requirement: Tab width is bounded and long titles truncate

Each tab SHALL impose a maximum width beyond which its title is truncated with an ellipsis while remaining hover-inspectable. Tabs SHALL shrink toward a minimum width as more tabs are opened; at the minimum width the strip scrolls rather than shrinking tabs further. The close control of every visible tab SHALL remain fully visible and operable at every width, and a truncated title SHALL NOT hide or crowd it out.

#### Scenario: Long filename truncates with ellipsis
- **WHEN** a tab's title is longer than the tab's maximum width allows
- **THEN** the title is displayed truncated with a trailing ellipsis and the tab does not exceed its maximum width

#### Scenario: Tabs shrink as tab count grows
- **WHEN** additional tabs are opened while the strip still has room
- **THEN** existing tabs narrow (truncating their titles further as needed) instead of immediately overflowing

#### Scenario: Close control stays operable on narrow tabs
- **WHEN** a tab is displayed at or near its minimum width
- **THEN** the tab's close control remains fully visible and clickable alongside the truncated title

### Requirement: Dirty indicator survives title truncation

A document tab's unsaved-changes indicator SHALL be rendered as an element separate from the title text, so truncating the title can never remove or obscure the indicator. A tab whose title is truncated SHALL show its unsaved state exactly as visibly as an untruncated tab.

#### Scenario: Truncated dirty tab still shows it is unsaved
- **WHEN** a tab with unsaved changes has its title truncated
- **THEN** the unsaved indicator is fully visible on the tab and is not part of the truncated text

### Requirement: The active tab is scrolled into view

Whenever the active tab changes through selection, opening, closing, or focusing an already-open file, the strip SHALL scroll the minimal amount needed to make the active tab fully visible, without changing the strip's position when the active tab is already fully visible.

#### Scenario: Switching to an off-screen tab reveals it
- **WHEN** the user activates a tab that is scrolled out of view (by shortcut, menu, or clicking a tab revealed by scrolling)
- **THEN** the strip scrolls just enough to fully reveal the newly active tab

#### Scenario: Activating a visible tab does not disturb the strip
- **WHEN** the user activates a tab that is already fully visible
- **THEN** the strip's scroll position does not change

### Requirement: Strip actions stay pinned outside the scroll area

Controls appended to the tab strip (the new-tab "+" button) SHALL remain visible and clickable at every scroll position and at every tab count, and SHALL NOT scroll with the tab strip's content.

#### Scenario: New-tab button remains reachable under overflow
- **WHEN** the strip is overflowing and scrolled to any position
- **THEN** the "+" new-tab button is visible and clicking it opens a new tab

### Requirement: Hovering a tab shows its full title and path

Hovering a tab SHALL present a tooltip containing the tab's full, untruncated title and, when the tab is backed by a file on disk, the file's full path. The tooltip SHALL appear regardless of whether the title is currently truncated, restoring any information lost to truncation.

#### Scenario: Tooltip on a truncated tab
- **WHEN** the pointer hovers over a tab whose title is truncated and the tab is file-backed
- **THEN** a tooltip shows the complete file name and its full path

#### Scenario: Tooltip on an untitled tab
- **WHEN** the pointer hovers over a tab that has no file on disk
- **THEN** the tooltip shows the tab's title without a path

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

### Requirement: A double-click in the empty trailing area opens a blank tab

In Compact and Standard layouts, a left-button double-click in the empty space between the last visible document tab and the pinned new-tab controls SHALL open and select exactly one new untitled, empty Markdown document, using the same behavior as File → New Tab.

#### Scenario: Double-clicking the empty trailing area creates a document
- **WHEN** the document tab strip has trailing space and the user double-clicks it with the left mouse button
- **THEN** a new untitled, empty Markdown document is appended and selected
- **AND** the previous documents remain open with their contents intact

#### Scenario: Other clicks keep their own behavior
- **WHEN** the user single-clicks the trailing space, double-clicks it with another mouse button, or double-clicks an existing tab
- **THEN** the empty-space gesture does not open a new document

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
