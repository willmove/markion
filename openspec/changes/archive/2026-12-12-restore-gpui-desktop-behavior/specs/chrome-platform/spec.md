## ADDED Requirements

### Requirement: Compact translucency reaches the desktop compositor

Compact secondary surfaces SHALL show the desktop backdrop on supported Windows configurations while the document stays opaque. Standard mode, disabled translucency or an unavailable Windows backdrop SHALL use solid surfaces. On Wayland the tint SHALL reflect the current blur capability and the background effect region SHALL follow the client silhouette when the protocol accepts a region.

#### Scenario: Toggle Windows Acrylic
- **WHEN** the user enables translucency in Compact mode on a supported active window
- **THEN** the toolbar, tabs, visible side panes and status bar expose the backdrop while the editor and preview retain their solid fills
- **AND** disabling it or leaving Compact restores solid surfaces immediately

#### Scenario: Fallback Windows swap chain
- **WHEN** the system cannot apply Acrylic or the swap chain ignores alpha
- **THEN** the window uses solid theme colors

#### Scenario: Wayland blur capability and shape
- **WHEN** the compositor withdraws or restores background blur
- **THEN** the tint follows the capability and any active blur matches the floating, tiled or maximized client corners

### Requirement: Named workspace and preferences focus targets

The focused workspace and Preferences panel SHALL expose distinct named accessibility nodes.

#### Scenario: Focus changes while opening Preferences
- **WHEN** assistive technology is active and the user opens Preferences from the workspace
- **THEN** focus moves from a named workspace to the localized Preferences dialog
