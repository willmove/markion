## MODIFIED Requirements

### Requirement: View modes and application chrome
The editor SHALL provide Source, Visual Edit, Split Preview and Read modes where supported, a toggleable sidebar (file tree / outline), normal in-window access to File, Edit, View, Paragraph, Format, Export, and Help with click-outside-to-close behavior, and a status bar outside temporary immersion. In Standard mode, when the sidebar is visible, its column SHALL begin directly below the menu bar and extend through both the document-tab band and main content region, while document-tab controls and document panes remain in the adjacent document-workspace column.

#### Scenario: View modes are switchable
- **WHEN** the user switches among the four supported Markdown modes
- **THEN** the editor pane layout updates accordingly

#### Scenario: In-window menu bar and status bar
- **WHEN** the editor is running in Standard mode outside immersion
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
The File menu on both menu surfaces the application renders — the native OS menu bar and the in-window menu bar dropdown — SHALL expose the synchronization entries as two submenus placed after the save group. These SHALL include a "Backup and Sync" submenu containing the open-sync-center entry (labeled "View Sync Status"), the "Version History" entry for the active document, "Sync Now", "Resolve Conflicts", and "Sync Setup", and an "Advanced Git Tools" submenu containing "Commit", "Fetch", "Pull", and "Push". Version History SHALL NOT remain a top-level File menu entry, and the in-window surface SHALL keep its existing rule of offering Version History only when a text document is active. No top-level synchronization category SHALL remain on either surface, and the in-window menu bar order SHALL stay File, Edit, View, Paragraph, Format, Export, Help. Every submenu entry SHALL dispatch the same action with the same effective shortcut as before the move, and all submenu titles and entry labels SHALL be routed through the localization layer like every other menu string.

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

### Requirement: Active document tab connects to the document workspace
Standard chrome SHALL align the multi-document tab strip to the document workspace. Compact chrome SHALL embed the tab strip in its shared top row even with one document. The selected tab SHALL have rounded upper corners and outward-curving lower corners. The active tab SHALL use the active theme's document-surface fill, SHALL have no visible lower boundary separating it from the workspace, and SHALL visually connect to the shared source, visual-edit, split-preview, or read workspace below. Inactive tabs SHALL remain visually separated from that workspace. The treatment SHALL use existing active-theme palette values and SHALL preserve all existing tab actions and state indicators.

#### Scenario: Tabs align with the workspace when the sidebar is visible
- **WHEN** multiple document tabs and the sidebar are visible in Standard mode
- **THEN** the document-tab controls begin at the document-workspace boundary rather than above the sidebar
- **AND** resizing the sidebar keeps the tab controls aligned with that boundary

#### Scenario: Active tab opens into every document view mode
- **WHEN** a tab is active in Edit, Visual Edit, Split Preview, or Read mode
- **THEN** the tab has rounded upper corners and outward-curving lower corners
- **AND** its background continues into the shared document workspace without a lower border or accent line separating them
- **AND** in Split Preview the connection identifies both source and preview panes as content of the same active tab

#### Scenario: Inactive tabs remain distinct
- **WHEN** multiple tabs are visible
- **THEN** inactive tabs use subdued fills without individual outlines and show a rounded hover highlight
- **AND** only the active tab appears connected to the document workspace

#### Scenario: Tab chrome follows the active theme
- **WHEN** the user switches among light, dark, or custom themes while multiple tabs are open
- **THEN** the active tab, inactive tabs, tab-band segments, borders, text, hover states, and workspace connection use the corresponding existing theme palette values

#### Scenario: Single-tab layout remains unchanged
- **WHEN** only one document tab is open in Standard chrome
- **THEN** neither the document tab bar nor its sidebar-alignment segment is rendered
- **AND** no tab-band height or spacing is added to the workspace

#### Scenario: Existing tab interactions are preserved
- **WHEN** the user switches or closes a tab, creates a new tab, or views a dirty document tab
- **THEN** the existing click targets, close behavior, new-tab action, dirty marker, keyboard navigation, and per-tab document state behave as before

## ADDED Requirements

### Requirement: Visible writing and reading controls
Outside immersion, the application SHALL display the effective mode in its existing top chrome. At normal desktop widths the writer SHALL be able to enter Read or return to the last supported editing mode in one activation. An adjacent mode picker SHALL directly select each supported Markdown mode and expose rendered layout options when applicable. Normal Compact chrome SHALL use one application row, separate from any required native title area. When space is constrained the controls SHALL adapt without covering document or system controls.

#### Scenario: Direct transitions on a normal desktop
- **WHEN** a Markdown document is open at 1180 by 760 logical pixels with default zoom in Compact or Standard
- **THEN** the named mode and a direct Read or Return to Editing action are visible
- **AND** choosing Split Preview in the picker reaches it directly while the View menu retains its single Source/Split Preview toggle

#### Scenario: Constrained workspace
- **WHEN** long localized titles, many tabs or zoom reduce the horizontal budget
- **THEN** Quick Open can collapse to its icon and reading actions to the named mode control before lower priority actions move to an accessible overflow list
- **AND** current tab, new tab, Files, Outline, Quick Open, mode, immersion and Preferences remain reachable without a second Compact row
- **AND** window dragging, resizing and system buttons retain their own hit targets

#### Scenario: Content-specific controls
- **WHEN** an image, source-only file or standalone diagram is active
- **THEN** only supported actions are available and switching back to Markdown restores its valid controls

### Requirement: Application command navigation
The application SHALL keep File, Edit, View, Paragraph, Format, Export and Help in that order on its in-window menus. Find, Replace, Find Next and Find Previous SHALL be grouped under Edit and removed from View. View SHALL group navigation, modes, panels, writing aids and appearance. Native and in-window menus and Quick Open SHALL present consistent effective bindings and availability for shared actions, preserving platform-specific roles, dynamic entries and existing shortcut overrides.

#### Scenario: A rebound Find action
- **WHEN** a writer changes the binding for Find
- **THEN** Edit and Quick Open show the effective keyboard equivalent and the same Find overlay opens once from any supported entry
- **AND** old overrides retain their action identities and View contains no duplicate Find action

#### Scenario: Navigation with a keyboard
- **WHEN** the user navigates open categories, nested commands and an overflowing menu by keyboard
- **THEN** the focused eligible item is visible, confirmation dispatches once, back navigation returns to the parent and the final dismissal restores focus
- **AND** a pointer can cross from the active parent to a flipped child panel without losing the target

### Requirement: Consistent desktop surfaces and feedback
The desktop SHALL distinguish document content, navigation, transient panels, selection, focus and error states across themes. Primary surfaces SHALL retain square corners and opaque backgrounds. All new controls SHALL have localized names and keyboard access. Current state and destructive scope SHALL have cues beyond color. Persistent source counts SHALL be distinguishable from view modes. Non-critical feedback SHALL NOT obscure an unresolved save failure or conflict.

#### Scenario: A pending save and a failed save
- **WHEN** the active document fails to save and a routine operation then succeeds
- **THEN** the user can still identify the affected file and reach a recovery action without guessing from the color of the status bar
- **AND** the active mode, draft or destination state and raw character count remain distinguishable

#### Scenario: Reveal navigation without losing the writing surface
- **WHEN** Files, a detached Outline or a docked assistant no longer fits with the document
- **THEN** responsive compression and temporary overlays retain saved widths and keep the active input reachable
- **AND** a later increase in space restores requested panels, without reopening manually closed ones

#### Scenario: Keyboard and assistive access
- **WHEN** a user inspects mode controls, menu items, tabs and dialogs through keyboard focus or a desktop assistive client
- **THEN** the current language, selected state, disabled state and available action are conveyed where applicable
- **AND** focus remains visible in light, dark and custom themes and returns to a live origin after dismissal

### Requirement: Context and supporting surfaces preserve user intent
File, folder and tab menus SHALL identify and retain the invoked object. Save and recovery, import and export, publishing, sync, conflict and assistant surfaces SHALL make the subject, primary next step and outcome identifiable. Existing permissions, confirmations, cancellation limits, local-only paths and data protection SHALL remain in force.

#### Scenario: The clicked tab is different from the active tab
- **WHEN** the user opens a context menu on another tab or file
- **THEN** path and management actions are scoped to that object and stale targets are rejected
- **AND** an untitled tab has no path-dependent action and bulk closure still protects dirty tabs

#### Scenario: Secondary workflows do not start side effects
- **WHEN** the user inspects an export, publishing, sync or AI surface
- **THEN** its current scope and available next action are clear without starting a new transfer, overwrite, publish or AI request merely to show that surface
- **AND** the user can return to a running operation and distinguish success, failure and supported cancellation

### Requirement: Presentation changes preserve responsiveness
Showing, navigating and dismissing menus, tooltips and panels SHALL preserve the current document bytes, history, dirty state, version and shared derivations. Pointer motion and typing SHALL NOT cause synchronous workspace scans, network calls or repository refreshes. Feedback SHALL respect reduced motion and SHALL NOT delay input or force periodic repaints in idle hidden windows.

#### Scenario: Repeated pointer movement on an unchanged large document
- **WHEN** the pointer repeatedly crosses menus, the block gutter and a large file tree
- **THEN** the unchanged document reuses derived data, text handles and highlighting and the tree renders a bounded number of rows
- **AND** hover leaves body line breaks and scrolling unchanged

#### Scenario: Reduced motion
- **WHEN** motion reduction is requested or motion support cannot be established
- **THEN** panels display without animation and their controls are actionable immediately

### Requirement: Shared control behavior without an editor
The desktop SHALL provide a project-owned set of control roles, interaction states and navigation rules verifiable without an editor, document, desktop toolkit or window. Common controls SHALL consume explicit presentation data and report intent to the owning surface. They SHALL NOT access the live document, execute a command, read preferences or perform clipboard, network or storage operations themselves. The host SHALL own action availability, localization, current-target validation and execution. Native platform controls SHALL retain their platform behavior.

#### Scenario: Exercise the controls without a document
- **WHEN** a headless test supplies synthetic labels, state, menu items and movement or activation events
- **THEN** disabled entries cannot activate, navigation skips separators, and one accepted activation yields exactly one intent carrying the supplied item identity
- **AND** the test needs neither an initialized editor nor a desktop backend

#### Scenario: Equivalent in-window menu rows
- **WHEN** the same command is available in the application menu and an ordinary text context menu
- **THEN** equivalent rows share typography, padding, shortcut placement, focus indication, disabled behavior and accessible semantics
- **AND** each origin retains its exact target and can use an appropriate localized scope label

#### Scenario: Original owner disappears
- **WHEN** a panel closes or is replaced before a pending activation or focus return arrives
- **THEN** the old event cannot change the document, clipboard, active menu or focus of a replacement panel even if it reuses the same row position

### Requirement: Reproducible desktop compatibility fixes
The desktop SHALL retain one coherent standalone toolkit release for the core and selected platform backends. Project-owned changes SHALL be verifiable from authenticated upstream package content, declared packaging differences and ordered local fixes, independently of any other application's toolkit fork. Each fix SHALL identify the behavior preserved, a check and the conditions for removal. Ordinary builds SHALL NOT need to download extra upstream sources or regenerate patches.

#### Scenario: Verify an unchanged desktop baseline
- **WHEN** the recorded upstream packages and the local change records are verified in an isolated directory
- **THEN** the reconstructed sources match the desktop overrides including file membership, with only explicitly declared packaging normalization
- **AND** the verification leaves the tracked source tree and lockfile unchanged

#### Scenario: An unrecorded edit or invalid baseline
- **WHEN** a package digest is wrong, a patch fails to apply or an undeclared file difference is present
- **THEN** verification fails and identifies the affected package and failing stage or file
- **AND** a missing upstream package is reported as unavailable and cannot be counted as a pass

#### Scenario: Upstream absorbs a local fix
- **WHEN** a desktop upgrade is evaluated with a candidate fix removed
- **THEN** the fix can be retired only after the affected behavior passes its regression check and the remaining patch series reproduces the intended sources
