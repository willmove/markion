## MODIFIED Requirements

### Requirement: View modes and application chrome
The editor SHALL provide source, split, and preview view modes, a toggleable sidebar (file tree / outline), in-window access to File, Edit, View, Paragraph, Format, Export, and Help with click-outside-to-close behavior, and a status bar. In Standard mode, when the sidebar is visible, its column SHALL begin directly below the menu bar and extend through both the document-tab band and main content region, while document-tab controls and document panes remain in the adjacent document-workspace column.

#### Scenario: View modes are switchable
- **WHEN** the user switches between source, split, and preview modes
- **THEN** the editor pane layout updates accordingly

#### Scenario: In-window menu bar and status bar
- **WHEN** the editor is running in Standard mode
- **THEN** a visible in-window menu bar and a status bar are present, and open menus close on outside click

#### Scenario: Visible sidebar occupies the workspace from its top edge
- **WHEN** the Files or Outline sidebar is visible in Standard mode
- **THEN** the sidebar begins immediately below the menu bar and its tab controls occupy the top of that column
- **AND** no empty document-tab-band spacer is rendered above the sidebar
- **AND** any visible document-tab controls begin in the adjacent document-workspace column and remain aligned when the sidebar is resized

#### Scenario: Hidden sidebar returns the full workspace width
- **WHEN** the sidebar is hidden in Standard mode
- **THEN** the document-tab controls and document panes use the full available workspace width below the menu bar

### Requirement: Backup and Sync and Advanced Git Tools submenus live in the File menu
The File menu on both menu surfaces the application renders — the native OS menu bar and the in-window menu bar dropdown — SHALL expose the synchronization entries as two submenus placed after the save group: a "Backup and Sync" submenu containing the open-sync-center entry (labeled "View Sync Status"), the "Version History" entry for the active document, "Sync Now", "Resolve Conflicts", and "Sync Setup"; and an "Advanced Git Tools" submenu containing "Commit", "Fetch", "Pull", and "Push". Version History SHALL NOT remain a top-level File menu entry, and the in-window surface SHALL keep its existing rule of offering Version History only when a text document is active. No top-level synchronization category SHALL remain on either surface, and the in-window menu bar order SHALL stay File, Edit, View, Paragraph, Format, Export, Help. Every submenu entry SHALL dispatch the same action with the same effective shortcut as before the move, and all submenu titles and entry labels SHALL be routed through the localization layer like every other menu string.

#### Scenario: File menu hosts both submenus on both surfaces
- **WHEN** the user opens the File menu in the native OS menu bar or the in-window menu bar
- **THEN** a "Backup and Sync" submenu and an "Advanced Git Tools" submenu appear after the save group
- **AND** the "Backup and Sync" submenu lists View Sync Status, Version History, Sync Now, Resolve Conflicts, and Sync Setup
- **AND** the "Advanced Git Tools" submenu lists Commit, Fetch, Pull, and Push
- **AND** Version History no longer appears as a top-level File menu entry

#### Scenario: Version History stays tied to the active document
- **WHEN** a text document is active and the user invokes Version History from the "Backup and Sync" submenu on either surface
- **THEN** the sync center opens at the file-history page for that document, as the former top-level File entry did
- **WHEN** no text document is active in the in-window menu
- **THEN** the Version History entry is not offered, matching its pre-move availability

#### Scenario: No top-level synchronization category remains
- **WHEN** either menu surface is rendered
- **THEN** no top-level synchronization menu category exists
- **AND** the in-window menu bar shows File, Edit, View, Paragraph, Format, Export, Help in that order

#### Scenario: Moved entries dispatch unchanged actions
- **WHEN** the user invokes any entry from the two File-menu submenus on either surface
- **THEN** the same action runs as before the move with its existing effective shortcut, opening the sync center for View Sync Status, opening the active document's file-history page for Version History, running synchronization for Sync Now, opening conflict resolution for Resolve Conflicts, opening sync setup for Sync Setup, and running the corresponding Git operation for each Advanced Git Tools entry

#### Scenario: In-window submenus behave like the existing nested flyout
- **WHEN** the in-window File menu is open and the user hovers a "Backup and Sync" or "Advanced Git Tools" parent row
- **THEN** its flyout opens to the side of the File dropdown
- **AND** opening one flyout closes the other nested flyouts of the File menu
- **AND** an outside click or choosing an entry dismisses the flyout and the File menu together

#### Scenario: Submenu labels follow the active language
- **WHEN** the active interface language changes
- **THEN** the two submenu titles and all their entry labels re-render in the new language on both surfaces
- **AND** the "Backup and Sync" submenu title and the feature wording inside setup, status, and the sync center remain the same existing localized strings, with no duplicate top-level title left behind

### Requirement: In-window dropdowns align with their menu buttons in every language
In Standard mode, the in-window menu-bar dropdown panels SHALL open horizontally aligned with their title buttons for every interface language and under the machine's actual system UI font. The horizontal anchor SHALL be derived at runtime from measurements of the rendered menu-bar label widths in the active system UI font, combined with the menu bar's fixed layout paddings, rather than from fixed per-language offset constants. When the interface language changes, the dropdown anchors SHALL follow the new labels' measurements on the next menu open, and re-measurement SHALL be cached so steady-state rendering performs no additional text layout work.

#### Scenario: Every language aligns its dropdowns
- **WHEN** the user opens any Standard-mode top-level menu dropdown in any of the supported interface languages
- **THEN** the dropdown panel's left edge aligns with its title button's left edge

#### Scenario: Alignment holds on machines with different system UI fonts
- **WHEN** the application runs in Standard mode on a machine whose system UI font or font rendering differs from the development machine
- **THEN** the dropdown panels still align with their title buttons, because the anchor is measured with that machine's resolved UI font

#### Scenario: Language switch realigns immediately
- **WHEN** the interface language changes while Standard mode is active
- **AND** the user opens a menu dropdown afterwards
- **THEN** the dropdown aligns with the newly rendered title button for the new language

### Requirement: Open in-window menus track top-level pointer movement
The Standard in-window menu bar SHALL switch the visible dropdown to a different top-level menu when the pointer moves over that menu title while any top-level dropdown is already open. Pointer movement over top-level titles MUST NOT open a dropdown when no menu session is active. Existing click toggle and click-outside dismissal behavior SHALL remain available.

#### Scenario: Pointer switches an open menu
- **WHEN** the user clicks Format to open its in-window dropdown
- **AND** moves the pointer over the View menu title
- **THEN** the Format dropdown closes and the View dropdown opens without another click

#### Scenario: Pointer can continue across menus
- **WHEN** an in-window dropdown is open and the user moves the pointer across multiple different top-level menu titles
- **THEN** the visible dropdown follows the currently hovered title throughout the active menu session

#### Scenario: Idle menu bar does not open on hover
- **WHEN** no in-window dropdown is open and the pointer moves over a top-level menu title
- **THEN** no dropdown opens

#### Scenario: Existing dismissal behavior ends hover tracking
- **WHEN** the user dismisses an open dropdown by clicking its active title or outside the menu
- **THEN** the menu session closes
- **AND** subsequent pointer movement over top-level titles does not open a dropdown until the user clicks a title again

### Requirement: Client-side window controls when the platform requires them
The Standard menu bar and the Compact shared row SHALL render minimize, maximize/restore, and close controls at its right end, and SHALL expose its free space as a window drag region, whenever the platform reports client-side decorations. Platforms reporting server-side decorations (macOS, Windows, X11 sessions, Wayland compositors that grant server-side decorations) SHALL use their native window controls. Each control SHALL be rendered only when the platform reports it as supported, defaulting to rendered when the platform is silent. Minimize SHALL call the platform minimize API and maximize/restore SHALL toggle the platform maximize state; close SHALL follow the same unsaved-changes guard as the native window close. Window dragging SHALL begin only after the pointer moves past a small threshold from the press origin so clicks still complete, and a double-click on the drag region SHALL toggle maximize. All control tooltips SHALL be routed through the localization layer.

#### Scenario: Controls appear when the compositor requires client-side decorations
- **WHEN** the main window opens on a Wayland compositor that does not provide server-side decorations (GNOME/Mutter, as on Ubuntu 26.04)
- **THEN** minimize, maximize/restore, and close buttons are visible at the right end of the Standard menu bar or Compact shared row
- **AND** the window can be moved by dragging the row's drag region and maximized/restored by double-clicking that space

#### Scenario: Server-side-decorated platforms are unchanged
- **WHEN** the platform reports server-side decorations (macOS, Windows, an X11 session, or a Wayland compositor that granted them)
- **THEN** the selected in-window layout uses native window controls and exposes no custom window-control cluster or drag region

#### Scenario: Unsupported controls are hidden
- **WHEN** the platform reports a window control as unsupported
- **THEN** that control is not rendered

#### Scenario: Close honors unsaved changes
- **WHEN** the user clicks the client-side close button while documents are dirty or a Git operation is running
- **THEN** the existing unsaved-changes confirmation (or Git cancellation) flow runs, and the window closes only after the user saves or discards
- **WHEN** no documents are dirty or closing was already allowed
- **THEN** the window closes immediately with its layout persisted

#### Scenario: Tooltips follow the interface language
- **WHEN** the pointer hovers a window-control button
- **THEN** its tooltip renders in the active interface language like every other chrome string

## ADDED Requirements

### Requirement: Paragraph and Format menus group existing commands
The in-window and native application menus SHALL present separate Paragraph and Format categories. Paragraph SHALL contain Normal Paragraph, headings, lists, blockquote, fenced code, code-block formatting, and table commands. Format SHALL contain bold, italic, underline, strikethrough, inline code, inline math, superscript, subscript, clear formatting, link insertion, and the Images submenu. Commands SHALL retain their existing actions and effective shortcuts.

#### Scenario: Commands are available by category
- **WHEN** the user opens the application menus in Standard mode, Compact mode, or from the native application menu where available
- **THEN** Paragraph and Format appear as separate categories exposing their respective commands
- **AND** image documents retain the in-window formatting availability guard

### Requirement: Compact mode combines the workspace controls into a single row
Compact mode SHALL render a single full-width in-window row with a menu icon, a left sidebar toggle, an Outline toggle, document tabs, and a Preferences icon. Available client-side window controls SHALL remain on this row. A left click on the sidebar control SHALL hide or restore the left sidebar while preserving the independent visibility of a detached Outline panel. The Preferences icon SHALL open the normal Preferences panel. The Outline toggle SHALL remain available in both interface layouts, hide or restore Outline in its configured position, and preserve Files visibility when Outline is docked independently.

#### Scenario: The left sidebar can be collapsed and restored
- **WHEN** the user left-clicks the sidebar control in Compact mode
- **THEN** the left sidebar toggles visibility and the document workspace adjusts its width
- **AND** the sidebar control remains available for another click

#### Scenario: Outline can be restored from the workspace chrome
- **WHEN** the user clicks the Outline toggle with Outline docked on the left or right
- **THEN** Outline closes if visible or opens in its configured position if hidden
- **AND** when Outline is on the right, the Files pane retains its visibility

#### Scenario: Preferences can be opened from the shared row
- **WHEN** the user clicks the Preferences icon in Compact mode
- **THEN** the normal Preferences panel opens

### Requirement: Compact menus retain all application commands
The Compact menu icon SHALL open a menu of application categories followed by a direct Exit command below Help. Hovering over or clicking a category SHALL expose the same commands and shortcut labels as the corresponding Standard menu, except that Compact File SHALL omit Exit. Exit SHALL retain its localized label, effective shortcut and existing quit flow. Hovering another category SHALL switch the active command panel while the category list remains reachable. The user SHALL be able to return to the categories, reach nested menus in a narrow window, and dismiss the menu with an outside click or Escape. Native OS application menus and title bars SHALL follow their existing platform conventions.

#### Scenario: Exit is the final Compact command
- **WHEN** the user opens the Compact application menu and expands File
- **THEN** Exit appears only once, at the bottom of the first column below Help
- **AND** hovering Exit closes the command panel without quitting
- **AND** clicking Exit dismisses the menu and prompts for any unsaved changes before quitting

#### Scenario: Standard mode keeps Exit in File
- **WHEN** the user opens File in Standard mode
- **THEN** Exit remains the last command in File and the menu bar still ends with Help

#### Scenario: Categories open without a second click
- **WHEN** the user opens the Compact menu and moves the pointer over Paragraph or Format
- **THEN** the corresponding command panel opens and the pointer can move into it to click a command

#### Scenario: A user finds a nested action
- **WHEN** the user opens the Compact menu icon, chooses Format, and selects Images
- **THEN** the same image actions as in Standard mode are available

### Requirement: Compact secondary surfaces support theme-tinted translucency
Compact mode SHALL use a native theme-tinted backdrop behind the toolbar, document tabs, side panes, and status bar when window composition supports it and the translucency preference is enabled. Normal file and Outline rows SHALL inherit the pane backdrop. Active, selected, and hover fills SHALL remain translucent while their text and controls stay legible. Windows SHALL use a system backdrop with its native caption controls. Solid theme surfaces SHALL be used when the backdrop request is unsupported or the preference is disabled. Primary document surfaces SHALL stay opaque.

#### Scenario: Compact mode with composition
- **WHEN** the user enables Compact mode and its translucency preference on a system with window-background composition
- **THEN** the shared row, document tabs, Files and Outline entries, and other secondary workspace surfaces can show the composed backdrop
- **AND** Markdown editor and preview surfaces retain opaque theme backgrounds
