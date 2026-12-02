## ADDED Requirements

### Requirement: Linux translucency uses compositor behind-window blur and calibrated tint opacity
On Linux in translucent Compact mode, X11 windows SHALL request behind-window compositor blur when available and clear that hint when returning to opaque surfaces. Secondary chrome surfaces SHALL apply a Linux-calibrated theme-tint opacity higher than Windows Acrylic's tint so sidebars and toolbars remain calmly frosted and legible, increasing tint opacity further when the compositor does not advertise behind-window blur while keeping primary document surfaces opaque.

#### Scenario: Linux X11 with compositor blur renders a frosted backdrop
- **WHEN** Markion runs on a Linux X11 desktop whose compositor supports behind-window blur (such as UOS or KDE KWin) in Compact mode with translucency enabled
- **THEN** the window requests behind-window blur from the compositor
- **AND** secondary surfaces (toolbar/tab row, Files and Outline sidebars, status bar) use the calibrated Linux blurred tint opacity while primary document surfaces remain opaque

#### Scenario: Linux without compositor blur preserves legibility
- **WHEN** Markion runs on a Linux session whose compositor does not advertise behind-window blur in Compact mode with translucency enabled
- **THEN** secondary surfaces use a higher readability-preserving tint opacity than blurred Linux sessions so underlying desktop content does not obscure sidebar text

#### Scenario: Disabling translucency or leaving Compact mode clears blur and restores solid surfaces
- **WHEN** the user disables Compact translucency or switches to Standard mode on Linux
- **THEN** the behind-window blur request is cleared
- **AND** secondary chrome surfaces immediately return to opaque theme backgrounds

### Requirement: Deepin and UOS X11 sessions integrate a unified translucent top title bar
When an X11 compositor advertises `_DEEPIN_NO_TITLEBAR` support (such as UOS 25 `kwin_x11`), Markion SHALL suppress the opaque system titlebar while retaining native rounded corners, shadows, and resize borders, and SHALL render a unified topmost titlebar strip above the tab bar sharing the secondary chrome's translucent or solid fill, centered active document title, minimize/maximize-restore/close controls, drag, double-click maximize, right-click window menu, and fullscreen collapse.

#### Scenario: Unified title bar shares the frosted backdrop on UOS
- **WHEN** Markion opens on UOS 25 (`kwin_x11`) in Compact mode with translucency enabled
- **THEN** the topmost titlebar strip above the document tabs shares the same blurred backdrop and theme-tint opacity as the tab bar and sidebars while preserving native window corners and drop shadow
- **AND** primary document surfaces remain opaque

#### Scenario: Unified title bar retains native window interactions and fullscreen collapse
- **WHEN** the user drags, double-clicks, right-clicks, or activates minimize, maximize/restore, or close on the unified Linux titlebar
- **THEN** the window moves, toggles maximize, opens the native window menu, minimizes, or runs the unsaved-changes close guard respectively
- **AND** entering fullscreen collapses the titlebar strip cleanly

#### Scenario: Disabling translucency or using Standard mode returns the title bar to solid theme chrome
- **WHEN** the user disables Compact translucency or switches to Standard mode on UOS
- **THEN** the topmost titlebar strip immediately switches to the solid active-theme panel background alongside the rest of the window chrome

#### Scenario: Non-Deepin X11 compositors keep their existing decorations
- **WHEN** Markion runs on a Linux X11 desktop that does not advertise `_DEEPIN_NO_TITLEBAR`
- **THEN** the window retains its standard server-side decorations unchanged

### Requirement: Overlay pane scrollbars auto-hide when idle and smoothly expand on hover
Right-side vertical overlay scrollbars across scrollable workspace and modal panes SHALL remain hidden at rest when the pointer is outside the pane and not dragging. Hovering an overflowing pane SHALL smoothly reveal a slim, low-opacity thumb; hovering its right-side scrollbar gutter or thumb SHALL smoothly expand width and opacity without layout shift. Dragging SHALL hold the thumb expanded until release, and leaving the pane or window SHALL fade it back to hidden.

#### Scenario: Idle panes hide their overlay scrollbars
- **WHEN** an overflowing pane (editor, Visual Edit, preview, Files, Outline, or Preferences) is rendered and the pointer is neither hovering that pane nor dragging its thumb
- **THEN** its right-side scrollbar thumb is visually hidden while its right-edge drag target remains reachable

#### Scenario: Hovering a pane reveals a slim translucent scrollbar
- **WHEN** the pointer moves into an overflowing pane outside the right-side scrollbar gutter
- **THEN** the pane's right-side scrollbar smoothly animates from hidden into a slim, semi-transparent pill reflecting the current scroll position

#### Scenario: Hovering the scrollbar gutter expands width and prominence
- **WHEN** the pointer moves onto an overflowing pane's right-side scrollbar gutter or thumb
- **THEN** the thumb smoothly animates from thin to thicker and from softly translucent to more prominent without shifting pane content
- **AND** dragging the thumb keeps it expanded and prominent until mouse release even if the pointer moves horizontally off the gutter

#### Scenario: Moving the pointer away hides the scrollbar again
- **WHEN** the pointer leaves the pane or exits the window after not dragging
- **THEN** the scrollbar smoothly animates back to thin and hidden

## MODIFIED Requirements

### Requirement: Dense pane chrome with draggable scrollbars
Application chrome SHALL expose auto-hiding, draggable right-side vertical overlay scrollbars whenever content overflows in the source editor, Visual Edit, preview, Files, Outline, or Preferences scrollable regions; wheel and trackpad scrolling SHALL stay unchanged, and sidebar scrollbar drags SHALL NOT drive Sync scroll. Main pane gaps, outer padding, and visible separators SHALL stay compact while keeping resize handles draggable.

#### Scenario: Large source document exposes editor scrollbar
- **WHEN** the active document has more source lines than fit in the editor pane
- **THEN** hovering the editor pane or its right edge reveals a right-side vertical scrollbar
- **AND** dragging that scrollbar changes the visible source text

#### Scenario: Large rendered document exposes preview scrollbar
- **WHEN** the active document renders more preview content than fits in the preview pane
- **THEN** hovering the preview pane or its right edge reveals a right-side vertical scrollbar
- **AND** dragging that scrollbar changes the visible rendered content

#### Scenario: Large Visual Edit document exposes a scrollbar
- **WHEN** the active view mode is Visual Edit
- **AND** the visual document renders more content than fits in the visible surface
- **THEN** hovering the Visual Edit surface or its right edge reveals a right-side vertical scrollbar
- **AND** dragging that scrollbar changes the visible visual document content
- **AND** the thumb placement, hover-reveal behavior, and drag behavior match the Read-mode preview scrollbar

#### Scenario: Short or empty Visual Edit documents hide the scrollbar
- **WHEN** the active view mode is Visual Edit
- **AND** the visual document fits in the visible surface or the document is empty
- **THEN** no vertical scrollbar thumb is shown

#### Scenario: Overflowing Preferences panel region exposes a scrollbar
- **WHEN** the Preferences panel is open
- **AND** a scrollable panel region (General tab body, Appearance tab body, Shortcuts category sidebar, Shortcuts action list, or Export tab body) contains more content than fits its visible area
- **THEN** hovering that region or its right edge reveals a right-side vertical scrollbar thumb
- **AND** dragging the thumb with the left mouse button scrolls that region up and down
- **AND** the thumb position reflects the region's scroll offset

#### Scenario: Fitting Preferences panel content hides the scrollbar
- **WHEN** the Preferences panel is open
- **AND** a scrollable panel region's content fits within its visible area
- **THEN** no vertical scrollbar thumb is shown for that region

#### Scenario: Preferences panel wheel scrolling is preserved
- **WHEN** the Preferences panel is open
- **AND** the user scrolls a scrollable panel region with the mouse wheel or trackpad
- **THEN** the region scrolls exactly as before the draggable scrollbar was added
- **AND** the scrollbar thumb moves to reflect the new scroll offset

#### Scenario: Overflowing Files sidebar exposes a scrollbar
- **WHEN** the sidebar is visible on the Files tab
- **AND** the file-tree list contains more rows than fit in the visible list height
- **THEN** hovering the Files list or its right edge reveals a right-side vertical scrollbar thumb
- **AND** dragging that thumb with the left mouse button scrolls the file-tree rows up and down
- **AND** the thumb position reflects the list's scroll offset

#### Scenario: Fitting Files sidebar hides the scrollbar
- **WHEN** the sidebar is visible on the Files tab
- **AND** the file-tree list fits in the visible list height
- **THEN** no vertical scrollbar thumb is shown for the Files list

#### Scenario: Overflowing Outline sidebar exposes a scrollbar
- **WHEN** the sidebar is visible on the Outline tab or detached Outline panel for a Markdown document
- **AND** the visible outline rows exceed the panel height
- **THEN** hovering the Outline list or its right edge reveals a right-side vertical scrollbar thumb
- **AND** dragging that thumb with the left mouse button scrolls the heading rows up and down
- **AND** the thumb position reflects the list's scroll offset

#### Scenario: Fitting Outline sidebar hides the scrollbar
- **WHEN** the sidebar is visible on the Outline tab or detached Outline panel
- **AND** the visible outline rows fit in the panel height, or the active tab is an image
- **THEN** no vertical scrollbar thumb is shown for the Outline list

#### Scenario: Sidebar wheel scrolling is preserved
- **WHEN** the sidebar is visible on Files or Outline
- **AND** the user scrolls that list with the mouse wheel or trackpad
- **THEN** the list scrolls as it did before the draggable scrollbar was added
- **AND** the scrollbar thumb, when shown, moves to reflect the new scroll offset

#### Scenario: Sidebar scrollbar does not drive Sync scroll
- **WHEN** Sync scroll is enabled and the active view mode is Split Preview
- **AND** the user drags the Files or Outline scrollbar
- **THEN** the source editor and rendered preview keep their current independent scroll positions
- **AND** no Sync-scroll driver is recorded from the sidebar drag

#### Scenario: Main pane chrome is compact
- **WHEN** the editor renders the main content area
- **THEN** the visual gaps between the sidebar, editor pane, split divider, and preview pane are reduced to approximately 15% of the previous spacious padding
- **AND** source and preview content occupy the reclaimed space

#### Scenario: Resize handles remain usable
- **WHEN** the visible sidebar or editor/preview separator is compact
- **THEN** the user can still drag the separator handle to resize the corresponding panes

#### Scenario: Single-pane modes remain full-width
- **WHEN** the active view mode is Edit or Read
- **THEN** the visible editor or preview pane fills the remaining main workspace instead of retaining split-mode width
