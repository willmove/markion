# chrome-platform

## Purpose

Covers the application chrome: view modes, menus, status bar, themes, focus/typewriter modes, find/replace, preferences, cross-platform behavior, performance characteristics, and error feedback. Interface internationalization is tracked separately under the `ui-i18n` capability. Font-family/size configuration, per-theme code-highlight themes, extension-syntax toggles, error logging to file, and crash-report prompts are **not** part of this capability — they are future candidates.

## Requirements

### Requirement: View modes and application chrome
The editor SHALL provide source, split, and preview view modes, a toggleable sidebar (file tree / outline), a visible in-window menu bar (File, Edit, View, Format, Export, Help) with click-outside-to-close behavior, and a status bar. When the sidebar is visible, its column SHALL begin directly below the menu bar and extend through both the document-tab band and main content region, while document-tab controls and document panes remain in the adjacent document-workspace column.

#### Scenario: View modes are switchable
- **WHEN** the user switches between source, split, and preview modes
- **THEN** the editor pane layout updates accordingly

#### Scenario: In-window menu bar and status bar
- **WHEN** the editor is running
- **THEN** a visible in-window menu bar and a status bar are present, and open menus close on outside click

#### Scenario: Visible sidebar occupies the workspace from its top edge
- **WHEN** the Files or Outline sidebar is visible
- **THEN** the sidebar begins immediately below the menu bar and its tab controls occupy the top of that column
- **AND** no empty document-tab-band spacer is rendered above the sidebar
- **AND** any visible document-tab controls begin in the adjacent document-workspace column and remain aligned when the sidebar is resized

#### Scenario: Hidden sidebar returns the full workspace width
- **WHEN** the sidebar is hidden
- **THEN** the document-tab controls and document panes use the full available workspace width below the menu bar

### Requirement: Backup and Sync and Advanced Git Tools submenus live in the File menu
The File menu on both menu surfaces the application renders — the native OS menu bar and the in-window menu bar dropdown — SHALL expose the synchronization entries as two submenus placed after the save group: a "Backup and Sync" submenu containing the open-sync-center entry (labeled "View Sync Status"), the "Version History" entry for the active document, "Sync Now", "Resolve Conflicts", and "Sync Setup"; and an "Advanced Git Tools" submenu containing "Commit", "Fetch", "Pull", and "Push". Version History SHALL NOT remain a top-level File menu entry, and the in-window surface SHALL keep its existing rule of offering Version History only when a text document is active. No top-level synchronization category SHALL remain on either surface, and the in-window menu bar order SHALL stay File, Edit, View, Format, Export, Help. Every submenu entry SHALL dispatch the same action with the same effective shortcut as before the move, and all submenu titles and entry labels SHALL be routed through the localization layer like every other menu string.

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
- **AND** the in-window menu bar shows File, Edit, View, Format, Export, Help in that order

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

### Requirement: Source and Split Preview are one View-menu command
The application SHALL expose Source and Split Preview as one "Source/Split Preview" command in both the native View menu and the in-window View menu. The combined command SHALL replace the separate Source and Split Preview rows without removing the distinct Visual Edit, Read, or all-mode cycle controls.

#### Scenario: View menus show one source-layout command
- **WHEN** the user opens the native or in-window View menu
- **THEN** exactly one "Source/Split Preview" command is shown in place of the separate Source and Split Preview commands
- **AND** the Visual Edit and Read commands remain available

#### Scenario: Combined menu command follows the source-layout toggle
- **WHEN** the user invokes "Source/Split Preview" from either View menu
- **THEN** Source changes to Split Preview, Split Preview changes to Source, and Visual Edit or Read changes to Source

#### Scenario: Existing all-mode cycle remains available
- **WHEN** the user invokes the existing all-mode cycle control
- **THEN** it continues to cycle through the complete existing view-mode order

### Requirement: Open Recent in the File menu
The editor SHALL provide an Open Recent parent item in the in-window File menu that opens a nested submenu (next menu level). The submenu SHALL list the bounded recent Markdown files from the session/recent store (most recent first). Choosing a listed path SHALL open that document through the same open-document flow used by File → Open, including reuse of an already-open tab for the same path. The submenu SHALL also provide a Clear Recent Files action. When the recent list is empty, the Open Recent submenu SHALL show a localized empty-state placeholder and SHALL NOT invent fake paths. Recent file entries and Clear Recent Files SHALL NOT appear as siblings of New, Open, Save, or other primary File menu actions in the top-level File dropdown.

#### Scenario: Open Recent is a submenu parent in File
- **WHEN** the user opens the in-window File menu
- **THEN** Open Recent appears as a single parent item in the File dropdown
- **AND** recent file paths and Clear Recent Files are not listed as top-level File siblings

#### Scenario: Recent files appear under File → Open Recent
- **WHEN** the recent-files list contains one or more Markdown paths and the user opens the Open Recent submenu
- **THEN** the submenu lists those paths with the most recent first

#### Scenario: Choosing a recent file opens it
- **WHEN** the user chooses a path from the Open Recent submenu
- **THEN** that Markdown document opens in the editor through the existing open-document flow
- **AND** an already-open tab for the same path is reused when present

#### Scenario: Empty recent list shows a placeholder
- **WHEN** the recent-files list is empty and the user opens the Open Recent submenu
- **THEN** a localized empty-state placeholder is shown instead of file entries

#### Scenario: Clear Recent Files is available from the menu
- **WHEN** the user invokes Clear Recent Files from the Open Recent submenu
- **THEN** the recent-files list is cleared
- **AND** subsequent Open Recent submenu views show the empty-state placeholder

#### Scenario: Primary File actions stay reachable
- **WHEN** the recent-files list is at its configured capacity and the user opens the in-window File menu
- **THEN** Save, Save As, and later File actions remain visible in the top-level File dropdown without requiring the recent-files list to be scrolled as part of that same panel

### Requirement: Built-in and custom themes
The editor SHALL ship a fixed catalog of built-in themes (the original six — Paper, Ink, Solar, Forest, Rose, Graphite — kept first and in order, plus popular editor palettes) and SHALL load user-defined `.theme` files (hex-color key=value format) from the local themes directory. Theme names are identity keys written to the preferences file. Customization is via the `.theme` color format; CSS-based theming is **not** supported.

#### Scenario: Built-in catalog order is preserved
- **WHEN** the built-in theme catalog is enumerated
- **THEN** the original six themes appear first and in order, so legacy theme cycling keeps working

#### Scenario: Custom themes extend the list
- **WHEN** `.theme` files exist in the themes directory
- **THEN** they extend the theme list, with built-ins winning on name collisions

#### Scenario: Theme application and persistence
- **WHEN** the user selects a theme
- **THEN** it is applied immediately and its name is persisted to the preferences file

### Requirement: Focus mode and typewriter mode
The editor SHALL provide a focus mode that dims text outside the current paragraph and a typewriter mode that keeps the active caret's visual row at the vertical center of the currently edited surface. In Edit mode and the source pane of Split Preview mode, typewriter positioning SHALL use the current measured wrapped source layout and actual source viewport height. In Visual Edit mode, it SHALL use the current measured visual caret and virtual-list viewport geometry. The editor SHALL reconcile typewriter positioning after every typing action, caret navigation, enabling the mode, entering or switching an editable view or document, and layout-affecting width or typography change; it SHALL defer positioning until geometry for the current document version is available rather than applying stale geometry. During a Visual Edit mouse text selection whose anchor and endpoint are within the viewport inset, the editor SHALL preserve the viewport from mouse-down through dragging and mouse-up. The next typing action SHALL resume typewriter centering, including when input replaces the selection. Presentation-only boundary space SHALL make both the first and final editable rows centerable. Each mode SHALL be independently toggleable and persisted.

#### Scenario: Focus mode dims non-current paragraphs
- **WHEN** focus mode is enabled and the cursor is in a paragraph
- **THEN** text outside the current paragraph is rendered dimmed

#### Scenario: Typewriter mode centers measured source rows
- **WHEN** typewriter mode is enabled in Edit mode or the source pane of Split Preview mode
- **AND** the user types or moves the caret between hard lines or soft-wrapped visual rows
- **THEN** the active caret row is positioned within one current source line height of the source viewport's vertical center, except where the valid scroll range clamps the target
- **AND** the position is derived from current wrapped-layout geometry rather than hard-newline counts

#### Scenario: Typewriter mode centers the Visual Edit caret
- **WHEN** typewriter mode is enabled in Visual Edit mode
- **AND** the user types or navigates with the keyboard to another rendered row
- **THEN** the visible Visual Edit caret is positioned within one current caret-row height of the virtual-list viewport's vertical center, except where the valid scroll range clamps the target
- **AND** an initially unmeasured target row is revealed and then refined after its current caret geometry is measured

#### Scenario: Visual Edit mouse drag selection preserves the viewport
- **WHEN** typewriter mode is enabled in Visual Edit and the user starts dragging from a visible text row away from the viewport center
- **AND** the anchor and endpoint stay inside the viewport inset
- **THEN** the selection follows the pointer
- **AND** the viewport stays at its existing scroll position from the initial press through release

#### Scenario: Typing after a Visual Edit mouse selection recenters the caret
- **WHEN** typewriter mode is enabled in Visual Edit and the user types after releasing a mouse text selection away from the viewport center
- **THEN** the selected text is replaced by the typed text
- **AND** the resulting caret is positioned within one current caret-row height of the viewport's vertical center, except where the valid scroll range clamps the target

#### Scenario: Typewriter mode follows current layout geometry
- **WHEN** typewriter mode is enabled and a tab switch, view switch, pane or window resize, font change, or document edit invalidates the active editing surface's layout
- **THEN** centering waits for geometry that represents the active document's current version and current viewport
- **AND** stale geometry from a prior version, tab, view, width, or font does not change the visible scroll position
- **AND** the caret is recentered once the current geometry is available

#### Scenario: Typewriter mode supports the document tail without document mutation
- **WHEN** typewriter mode is enabled and the caret is on the final editable row
- **THEN** presentation-only trailing scroll room allows that row to approach the viewport center as closely as the valid scroll range permits
- **AND** centering does not change document text, dirty state, undo history, document version, or per-version derived Markdown cache identity

#### Scenario: Typewriter mode centers consecutive typing at document boundaries
- **WHEN** typewriter mode is enabled and the caret is on the first editable row, the final editable row, or any row between them
- **AND** the user types consecutive characters
- **THEN** each completed typing update leaves the caret row within one current caret-row height of the viewport's vertical center
- **AND** presentation-only leading and trailing space prevents natural scroll bounds from pinning the caret to the viewport top or bottom
- **AND** ordinary coarse reveal does not displace an already measured centered caret before refinement

#### Scenario: Typewriter mode leaves manual scrolling alone until caret activity
- **WHEN** typewriter mode is enabled and the user scrolls without typing or moving the caret
- **THEN** the editor does not continuously snap back to the caret
- **AND** the next typing or caret-navigation action recenters the caret

#### Scenario: Disabled typewriter mode preserves ordinary reveal behavior
- **WHEN** typewriter mode is disabled
- **THEN** source and Visual Edit surfaces do not force the active caret to the vertical center
- **AND** their existing minimum-distance caret reveal and manual scrolling behavior remain available

#### Scenario: Split Preview sync follows a typewriter source recenter
- **WHEN** typewriter mode and Sync scroll are enabled in Split Preview mode
- **AND** source caret activity recenters the source pane
- **THEN** the source pane is treated as the sync-scroll driver and the preview follows through the existing source-backed mapping
- **AND** follower reconciliation does not displace the centered source caret row

#### Scenario: Both modes persist
- **WHEN** the user toggles focus or typewriter mode
- **THEN** the choice is applied and persists across launches

### Requirement: Find and replace
The editor SHALL provide a compact floating Find / Replace workflow supporting case-sensitive and regular-expression search, next/previous navigation with wraparound, current/total counts, replace current, and replace all. Find and Replace fields SHALL behave as single-line text editors with caret placement, selection, keyboard editing, clipboard operations, and IME composition. Their editable content SHALL contain only the user-provided query or replacement value: field identity or guidance SHALL be rendered outside the editable value and SHALL NOT be inserted as a fixed prefix or placeholder inside the field.

In Edit, Split Preview, and Visual Edit modes, Find and Replace SHALL operate on canonical Markdown source. In Read mode, Find SHALL operate on user-visible selectable text in the rendered document rather than hidden Markdown syntax, and replacement SHALL be unavailable without changing the document or forcing a view-mode change. All matches that have a visible representation in the active search surface SHALL be highlighted with a subdued theme-aware treatment, the current match SHALL be visually distinct, and navigation SHALL reveal the current match in the visible source, Visual Edit, or Read pane.

The Find / Replace controls SHALL remain a compact floating overlay near the upper-right of the editor workspace, above the editor/preview panes, without consuming layout height or shifting the main workspace. The overlay SHALL provide an explicit close control that hides the overlay, clears active match highlighting and search focus, and preserves the current query and replacement text for a later reopen. The overlay, fields, buttons, disabled states, borders, hover states, match highlights, validation feedback, and summary text SHALL use the active theme palette rather than hard-coded light colors.

#### Scenario: Search with options
- **WHEN** the user enters a query and toggles case-sensitive or regex
- **THEN** matches are highlighted and the current/total counts are shown

#### Scenario: Navigate, replace, and replace all
- **WHEN** the user steps to next/previous, replaces the current match, or replaces all
- **THEN** the editor navigates/replaces accordingly and updates the match state

#### Scenario: Find overlay does not shift workspace layout
- **WHEN** the user opens Find or Replace
- **THEN** the controls appear as a compact upper-right floating overlay above the editor/preview workspace
- **AND** the tab bar, editor pane, preview pane, and status bar keep their existing layout positions

#### Scenario: Closing the overlay clears active highlights
- **WHEN** the Find / Replace overlay is visible and the user activates its close control or presses Escape
- **THEN** the overlay is hidden
- **AND** active search focus is cleared
- **AND** active match highlighting is cleared
- **AND** the current find query and replacement text are preserved for the next time Find or Replace opens

#### Scenario: Find overlay follows active theme
- **WHEN** the active theme changes
- **THEN** the Find / Replace overlay surface, input fields, buttons, disabled states, borders, hover states, match highlights, validation feedback, and summary text render using the active theme palette
- **AND** the overlay does not use hard-coded light-only chrome colors

#### Scenario: Existing Find and Replace behavior is preserved
- **WHEN** the user invokes existing Find / Replace shortcuts or actions
- **THEN** query editing, regex and case-sensitive toggles, next/previous navigation, match counts, replace current, and replace all continue to behave as before

#### Scenario: Field values exclude fixed prefixes and placeholders
- **WHEN** the Find or Replace field is rendered with an empty or non-empty value
- **THEN** its editable text contains exactly the user-provided value
- **AND** localized field identity or guidance is presented outside the editable value
- **AND** no fixed `Find`, `查找`, `Replace`, `替换`, colon, or placeholder text is prepended or inserted into the field value

#### Scenario: Find and Replace fields provide normal single-line editing
- **WHEN** a Find or Replace field has focus
- **THEN** pointer placement, Left, Right, Home, End, shifted selection, Select All, Backspace, Delete, Cut, Copy, Paste, and IME composition operate on that field
- **AND** those commands do not move, select, delete, or insert text in the document
- **AND** typed line breaks are not inserted into either field or the document

#### Scenario: Search keyboard commands navigate and move focus
- **WHEN** a search field has focus and the user presses Enter or Shift+Enter
- **THEN** the editor selects the next or previous match respectively, with wraparound
- **WHEN** the user presses Tab or Shift+Tab within the overlay
- **THEN** focus moves through the currently available Find / Replace controls without entering the document

#### Scenario: Search with options initializes a current result
- **WHEN** the user enters a non-empty valid query or toggles case-sensitive or regular-expression search
- **THEN** matching is recomputed for the active mode's search domain
- **AND** the first match at or after the current source caret or visible Read-mode position becomes current, wrapping to the first match when necessary
- **AND** the overlay shows a current/total count that never reports `0/N` when matches exist

#### Scenario: All matches and the current match are distinguishable
- **WHEN** a valid query has one or more matches
- **THEN** every match with a visible representation in the active search surface is highlighted
- **AND** the current match uses a stronger, theme-aware treatment than the other matches
- **AND** changing the current match updates the count and visible highlight without changing the query

#### Scenario: Navigate, replace current, and replace all
- **WHEN** the user steps to next/previous in an editable mode
- **THEN** the current source-backed match is revealed and selected
- **WHEN** the user replaces the current match
- **THEN** the replacement is applied to that exact match and the next surviving match becomes current
- **WHEN** the user replaces all matches
- **THEN** all matching source ranges are replaced as one undoable operation and the match state is recomputed

#### Scenario: Read mode searches visible rendered text
- **WHEN** the active view mode is Read and the user enters a valid query
- **THEN** Find matches selectable text visible in rendered headings, prose, lists, quotations, code, tables, footnotes, and visible HTML text
- **AND** it does not match hidden Markdown punctuation, non-visible link destinations, image resource paths, or other source-only syntax
- **AND** styling boundaries within one rendered textual run do not prevent a visible phrase from matching

#### Scenario: Read mode navigation reveals and highlights the result
- **WHEN** the user selects a Read-mode match through query initialization, next, or previous
- **THEN** the virtualized preview scrolls to reveal the owning rendered block
- **AND** the exact visible text range is highlighted as the current match
- **AND** no hidden source editor scroll is used as the only navigation feedback

#### Scenario: Replace remains unavailable in Read mode
- **WHEN** the user invokes Replace while the active view mode is Read
- **THEN** the Find overlay remains usable in Find-only form
- **AND** localized guidance outside the editable field states that replacement is unavailable in Read mode
- **AND** replacement controls cannot mutate the document
- **AND** the stored replacement value is preserved for a later editable mode

#### Scenario: Changing view mode refreshes the search domain
- **WHEN** the Find / Replace overlay remains open while the user enters or leaves Read mode
- **THEN** matches and highlights are recomputed for the new mode's search domain
- **AND** the query, replacement value, case-sensitive option, regular-expression option, and requested Find/Replace form are preserved
- **AND** replacement controls become unavailable in Read mode and available again on return to an editable mode

#### Scenario: Invalid regular expression is actionable
- **WHEN** regular-expression search is enabled and the query is invalid
- **THEN** the overlay displays localized validation feedback and an invalid field treatment
- **AND** stale match highlights and the current match are cleared
- **AND** replace-current and replace-all actions are disabled
- **AND** the document remains unchanged

#### Scenario: Empty and no-match states clear stale actions
- **WHEN** the query is empty or a valid query has no matches
- **THEN** the overlay presents the corresponding localized state rather than a stale current/total count
- **AND** stale highlights and the current match are cleared
- **AND** replacement actions that require a match are disabled

#### Scenario: Existing Find and Replace entry points are preserved
- **WHEN** the user invokes existing Find, Replace, Find Next, or Find Previous menu items, shortcuts, or actions
- **THEN** the overlay and navigation behavior follow this requirement without changing the configured shortcut bindings

### Requirement: Narrow-scope preferences with persistence and reset
The editor SHALL provide a Preferences panel and a persisted preferences file covering: theme (and custom theme selection), focus mode, typewriter mode, code-line-numbers, sidebar visibility, sidebar tab, Heading menu depth (H1–H5 default, optional H1–H6), source-editor font size, rendered-document font size, rendered paragraph spacing, Markdown auto-pair, and menu-action shortcut overrides. The preferences file SHALL be TOML (`config.toml` in the Markion config directory) with every field optional and defaulted, and SHALL additionally carry an `[auto_save]` section with `enabled` (default true), `silent_save` (default true), and `delay_secs` (default 5). The Preferences panel SHALL expose `silent_save` and `delay_secs`; `enabled` SHALL remain configurable only via the config file, not the panel. On startup, if `config.toml` does not exist but a legacy `preferences.conf` (the retired `key=value` format) does, the editor SHALL migrate it to `config.toml` once and thereafter ignore the legacy file. The editor SHALL also offer a preference reset action and a preferences summary in the Help menu. Font family, code-highlight theme, extension-syntax toggles, and image-uploader credentials are **not** configurable through this requirement's historical scope (font-family controls elsewhere do not expand this list).

#### Scenario: Supported preferences persist and restore
- **WHEN** the user changes a supported preference (theme, focus mode, typewriter mode, code line numbers, sidebar visibility, sidebar tab, Heading menu depth, source-editor font size, rendered-document font size, rendered paragraph spacing, Markdown auto-pair, a menu-action shortcut override, silent save, or auto-save delay)
- **THEN** the change is written to `config.toml` and restored on the next launch

#### Scenario: Legacy preferences file is migrated once
- **WHEN** the editor starts with no `config.toml` but a legacy `preferences.conf` present
- **THEN** the legacy values are loaded, written out as `config.toml`, and used; subsequent launches read only `config.toml`
- **AND** missing `[auto_save] silent_save` defaults to true

#### Scenario: Partial or missing config falls back to defaults
- **WHEN** `config.toml` is missing, or present but omits fields (including `silent_save`)
- **THEN** missing values take their documented defaults and the editor starts normally
- **AND** a missing `markdown_auto_pair` key defaults to enabled

#### Scenario: Preferences summary and reset
- **WHEN** the user opens the Help → preferences summary or triggers the reset action
- **THEN** a summary including supported typography values, Markdown auto-pair, and auto-save panel settings is shown, or all preferences including typography, Markdown auto-pair (default on), shortcut overrides, and `[auto_save]` defaults (`enabled` true, `silent_save` true, `delay_secs` 5) are reset to their defaults

### Requirement: Cross-platform desktop application
The editor SHALL run as a GPUI desktop application and SHALL build and run on Windows (the primary developed platform); the same source targets macOS and Linux via GPUI. On Windows the binary is built as a GUI-subsystem executable.

#### Scenario: Windows build and run
- **WHEN** the project is built on Windows
- **THEN** it produces a GUI-subsystem executable that can be launched directly or via `cargo run`

### Requirement: Derived-state caching for typing-path responsiveness
For each document version, the editor SHALL cache the derived Markdown state (preview blocks, outline, stats, line count) and share it via `Arc`, memoize syntax highlighting across edits, skip derived caches in undo snapshots, and reuse a cached text handle per version. Note this is full-reparse-plus-memoization, not incremental parsing; lazy offscreen rendering and memory-pressure degradation are **not** implemented.

#### Scenario: Derived state is cached per version
- **WHEN** the document is at a given text version
- **THEN** preview blocks, outline, stats, and line count are computed at most once for that version and shared without recomputation

#### Scenario: Highlighting is memoized and bounded
- **WHEN** the same `(language, code)` code block is encountered across edits
- **THEN** its highlighting result is reused, and the highlight cache evicts entries beyond a bounded size

### Requirement: In-app error feedback
The editor SHALL surface operation failures (file read/write, export steps, math validation, empty clipboard, no selection, etc.) as user-facing status messages. Error logging to a local file and a crash-report prompt on next launch are **not** implemented.

#### Scenario: Failures are surfaced as status
- **WHEN** an operation (file I/O, export, etc.) fails
- **THEN** the editor shows a user-facing status message describing the failure

### Requirement: Diagnostic file logging
The editor SHALL write diagnostic logs to a platform-appropriate Markion log directory (Linux `~/.cache/markion/logs`, macOS `~/Library/Logs/Markion`, Windows `%LOCALAPPDATA%\Markion\Logs`) using daily rotation and keeping at most the last 7 files. The default level SHALL be `info`, overridable via the `RUST_LOG` environment variable. Logging SHALL be initialized at startup and record at minimum: startup (with version), preference load/migration events, auto-save failures, and export-engine fallbacks. Logging failures SHALL never prevent the editor from starting.

#### Scenario: Logs rotate daily and are bounded
- **WHEN** the editor runs across multiple days
- **THEN** each day gets its own log file and no more than 7 files are retained

#### Scenario: Log level override
- **WHEN** the editor is launched with `RUST_LOG=debug`
- **THEN** debug-level events are recorded for that run

#### Scenario: Logging failure is non-fatal
- **WHEN** the log directory cannot be created or opened
- **THEN** the editor starts normally without file logging

### Requirement: Read mode preview width
In Read mode and Visual Edit mode, the editor SHALL constrain rendered content to a default maximum width of 800px unless an explicit reading measure replaces that cap, and center that content within the available pane. The editor SHALL provide a persisted "Preview adaptive width" preference that is disabled by default; when enabled, Read mode and Visual Edit mode rendered content SHALL use the full available pane width. This width preference SHALL NOT affect Edit mode or Split Preview mode.

#### Scenario: Read mode defaults to readable width
- **WHEN** the active view mode is Read and Preview adaptive width is disabled and no reading measure is set
- **THEN** rendered preview content is centered and constrained to a maximum width of 800px

#### Scenario: Adaptive width restores full-width Read mode
- **WHEN** the active view mode is Read and Preview adaptive width is enabled
- **THEN** rendered preview content uses the full available preview pane width

#### Scenario: Visual Edit mode defaults to readable width
- **WHEN** the active view mode is Visual Edit and Preview adaptive width is disabled and no reading measure is set
- **THEN** rendered visual edit content is centered and constrained to a maximum width of 800px

#### Scenario: Adaptive width restores full-width Visual Edit mode
- **WHEN** the active view mode is Visual Edit and Preview adaptive width is enabled
- **THEN** rendered visual edit content uses the full available pane width

#### Scenario: Split Preview mode remains full pane width
- **WHEN** the active view mode is Split Preview
- **THEN** rendered preview content uses the full preview pane width regardless of the Preview adaptive width preference

#### Scenario: Edit mode remains full pane width
- **WHEN** the active view mode is Edit
- **THEN** the source editing surface uses the full pane width regardless of the Preview adaptive width preference

#### Scenario: First preview after immersion
- **WHEN** a writer enters and exits immersion in Visual Edit before opening Split for the first time
- **THEN** the preview opens at the same location as a direct switch from Visual Edit

### Requirement: Preview adaptive width preference persistence
The editor SHALL persist the Preview adaptive width preference in the existing preferences file as an optional boolean that defaults to disabled when missing or invalid. The preference SHALL be included in preferences reset behavior and restored on launch.

#### Scenario: Missing preference falls back to disabled
- **WHEN** the preferences file omits the Preview adaptive width setting
- **THEN** the editor starts with Preview adaptive width disabled

#### Scenario: Preference round-trips
- **WHEN** the user enables Preview adaptive width and restarts the editor
- **THEN** Preview adaptive width remains enabled

#### Scenario: Reset restores readable default
- **WHEN** the user resets preferences
- **THEN** Preview adaptive width is disabled

### Requirement: Dense pane chrome with draggable scrollbars
The application chrome SHALL provide visible, right-side vertical scrollbars for the source editor pane, Visual Edit surface, and rendered preview pane when their content exceeds the visible area. The Visual Edit scrollbar SHALL match the Read-mode preview overlay in placement and drag behavior. The Preferences panel SHALL provide the same draggable, right-side vertical scrollbars for each of its scrollable regions — the General tab body, the Appearance tab body, the Shortcuts category sidebar, the Shortcuts action list, and the Export tab body — whenever a region's content exceeds its visible area; wheel and trackpad scrolling SHALL continue to work unchanged. The visible left sidebar SHALL provide the same draggable, right-side vertical scrollbar for the Files tree list and the Outline heading list whenever that list exceeds its visible height; wheel and trackpad scrolling SHALL continue to work unchanged, and dragging a sidebar scrollbar SHALL NOT drive Sync scroll. The editor SHALL keep main pane gaps, outer padding, and visible separator chrome compact so the source and preview content occupy substantially more of the available window area than the prior spacious layout. Resize handles SHALL remain draggable even when their visible separator is compact.

#### Scenario: Large source document exposes editor scrollbar
- **WHEN** the active document has more source lines than fit in the editor pane
- **THEN** the editor pane shows a right-side vertical scrollbar
- **AND** dragging that scrollbar changes the visible source text

#### Scenario: Large rendered document exposes preview scrollbar
- **WHEN** the active document renders more preview content than fits in the preview pane
- **THEN** the preview pane shows a right-side vertical scrollbar
- **AND** dragging that scrollbar changes the visible rendered content

#### Scenario: Large Visual Edit document exposes a scrollbar
- **WHEN** the active view mode is Visual Edit
- **AND** the visual document renders more content than fits in the visible surface
- **THEN** the Visual Edit surface shows a right-side vertical scrollbar
- **AND** dragging that scrollbar changes the visible visual document content
- **AND** the thumb placement and drag behavior match the Read-mode preview scrollbar

#### Scenario: Short or empty Visual Edit documents hide the scrollbar
- **WHEN** the active view mode is Visual Edit
- **AND** the visual document fits in the visible surface or the document is empty
- **THEN** no vertical scrollbar thumb is shown

#### Scenario: Overflowing Preferences panel region exposes a scrollbar
- **WHEN** the Preferences panel is open
- **AND** a scrollable panel region (General tab body, Appearance tab body, Shortcuts category sidebar, Shortcuts action list, or Export tab body) contains more content than fits its visible area
- **THEN** that region shows a right-side vertical scrollbar thumb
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
- **THEN** the Files list shows a right-side vertical scrollbar thumb
- **AND** dragging that thumb with the left mouse button scrolls the file-tree rows up and down
- **AND** the thumb position reflects the list's scroll offset

#### Scenario: Fitting Files sidebar hides the scrollbar
- **WHEN** the sidebar is visible on the Files tab
- **AND** the file-tree list fits in the visible list height
- **THEN** no vertical scrollbar thumb is shown for the Files list

#### Scenario: Overflowing Outline sidebar exposes a scrollbar
- **WHEN** the sidebar is visible on the Outline tab for a Markdown document
- **AND** the visible outline rows exceed the panel height
- **THEN** the Outline list shows a right-side vertical scrollbar thumb
- **AND** dragging that thumb with the left mouse button scrolls the heading rows up and down
- **AND** the thumb position reflects the list's scroll offset

#### Scenario: Fitting Outline sidebar hides the scrollbar
- **WHEN** the sidebar is visible on the Outline tab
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

### Requirement: Sync scroll preference
The editor SHALL provide a persisted "Sync scroll" preference, disabled by default, that when enabled and the active view mode is Split Preview SHALL couple the source editor and rendered preview by document location rather than by whole-document scroll percentage. Scrolling either pane by mouse wheel, trackpad, scrollbar drag, or an existing editor navigation action SHALL establish a source-backed viewport anchor at that pane's top content edge; the other pane SHALL align the corresponding source location at its own top content edge, except where clamping at the start or end of a scrollable range prevents exact top alignment. The mapping SHALL use rendered blocks' source ranges, SHALL interpolate relative progress within a source-backed block, and SHALL deterministically bridge source gaps that have no rendered content. The preference SHALL have no effect in Edit, Visual Edit, or Read mode, where both panes are not visible.

Synchronization SHALL be a no-op in a direction whose driving pane has no scrollable range or whose current preview mapping cannot identify a valid source location. When the preview list contains blocks for an older document version, synchronization SHALL NOT use those stale source ranges or force a Markdown parse; it SHALL retain the latest driving-pane intent and reconcile once the normal debounced preview update supplies a current mapping. A source-to-preview jump whose target virtual row has not been measured SHALL first reveal that row and then refine the within-row offset after layout, without falling back to whole-document percentage coupling or entering a feedback loop. Synchronization SHALL NOT reset the preview list, mutate the document, force a Markdown reparse, or disturb per-version derived-state caches.

#### Scenario: Sync scroll defaults to off
- **WHEN** the editor starts with no `sync_scroll` value in the preferences file
- **THEN** Sync scroll is disabled and the source editor and preview panes scroll independently as before

#### Scenario: Scrolling the editor aligns the corresponding preview content
- **WHEN** Sync scroll is enabled, the active view mode is Split Preview, and the user scrolls the source editor pane
- **THEN** the rendered preview aligns the block and relative block position corresponding to the source location at the editor viewport anchor
- **AND** the result is independent of unrelated differences between the panes' total scrollable heights

#### Scenario: Scrolling the preview aligns the corresponding source content
- **WHEN** Sync scroll is enabled, the active view mode is Split Preview, and the user scrolls the rendered preview pane
- **THEN** the source editor aligns the source location and relative block position represented at the preview viewport anchor
- **AND** the follower movement does not become a new preview-driving scroll on the next frame

#### Scenario: Non-uniform rendered blocks do not accumulate drift
- **WHEN** a Split Preview document contains blocks whose rendered heights differ substantially from their source heights, such as images, tables, wrapped prose, or code fences
- **AND** the user scrolls through multiple such blocks with Sync scroll enabled
- **THEN** each pane continues to show the same source-backed block near its viewport anchor instead of drifting according to total document percentage

#### Scenario: Source positions without rendered content bridge deterministically
- **WHEN** the editor viewport anchor falls in blank lines, link definitions, or another source interval with no independently rendered preview block
- **THEN** the preview target is derived from the adjacent source-backed block anchors
- **AND** continued scrolling across that interval does not jump to an unrelated document region

#### Scenario: An unmeasured preview target is refined after layout
- **WHEN** an editor-driven scrollbar jump targets a virtualized preview row that has not yet been measured
- **THEN** the preview first reveals the source-matched row
- **AND** after that row is measured, the preview refines its within-row offset to the source-mapped position without oscillating back to the editor pane

#### Scenario: Stale preview blocks defer source-mapped reconciliation
- **WHEN** the document version is newer than the source ranges represented by the debounced preview list
- **AND** the user scrolls either pane with Sync scroll enabled
- **THEN** the editor does not use the stale ranges and does not synchronously reparse Markdown
- **AND** once current preview blocks arrive through the normal debounce path, the latest driving pane reconciles the other pane by source location

#### Scenario: Sync scroll is inactive outside Split Preview
- **WHEN** Sync scroll is enabled but the active view mode is Edit, Visual Edit, or Read
- **THEN** scrolling the visible pane does not affect any other pane and the preference persists without error

#### Scenario: A pane with no scrollable range does not drive the other
- **WHEN** Sync scroll is enabled, the view mode is Split Preview, and one pane's content fits within its viewport
- **THEN** that pane does not move the other pane, and the other pane may still scroll independently

#### Scenario: Document boundaries remain clamped
- **WHEN** a source-mapped target would place either pane before its start or beyond its maximum scroll offset
- **THEN** that pane is clamped to the corresponding document boundary
- **AND** reaching the document start or end in the driving pane reaches the same boundary in the follower pane

### Requirement: Sync scroll preference persistence
The editor SHALL persist the Sync scroll preference in the existing preferences file as an optional boolean that defaults to disabled when missing or invalid. The preference SHALL be included in preferences reset behavior, restored on launch, and migrated from a legacy `preferences.conf` file that contains a `sync_scroll` line.

#### Scenario: Missing preference falls back to disabled
- **WHEN** the preferences file omits the `sync_scroll` setting
- **THEN** the editor starts with Sync scroll disabled

#### Scenario: Invalid value falls back to disabled
- **WHEN** the preferences file contains a `sync_scroll` value that is not a valid boolean
- **THEN** the editor starts with Sync scroll disabled rather than failing

#### Scenario: Preference round-trips
- **WHEN** the user enables Sync scroll and restarts the editor
- **THEN** Sync scroll remains enabled

#### Scenario: Reset restores disabled default
- **WHEN** the user resets preferences
- **THEN** Sync scroll is disabled

#### Scenario: Legacy preferences file migrates the setting
- **WHEN** the editor starts with a legacy `preferences.conf` containing `sync_scroll=true` and no `config.toml`
- **THEN** the value is migrated into `config.toml` and Sync scroll starts enabled

### Requirement: In-window menus SHALL follow the active theme
The in-window menu bar and dropdown menus SHALL derive their backgrounds, text colors, borders, separators, and active states from the active theme palette so both light and dark themes remain readable and visually consistent with the editor chrome.

#### Scenario: Menu bar adapts to a dark theme
- **WHEN** the active theme is a dark theme such as One Dark or GitHub Dark
- **THEN** the in-window menu bar and dropdown menus render with dark-compatible backgrounds and readable text

#### Scenario: Menu bar adapts to a light theme
- **WHEN** the active theme is a light theme such as Paper or GitHub Light
- **THEN** the in-window menu bar and dropdown menus render with light-compatible backgrounds and readable text

#### Scenario: Changing theme updates menus
- **WHEN** the user selects a different theme from Preferences
- **THEN** the in-window menu bar and any subsequently opened dropdown use the newly active theme palette

### Requirement: In-window dropdowns align with their menu buttons in every language
The in-window menu-bar dropdown panels SHALL open horizontally aligned with their title buttons for every interface language and under the machine's actual system UI font. The horizontal anchor SHALL be derived at runtime from measurements of the rendered menu-bar label widths in the active system UI font, combined with the menu bar's fixed layout paddings, rather than from fixed per-language offset constants. When the interface language changes, the dropdown anchors SHALL follow the new labels' measurements on the next menu open, and re-measurement SHALL be cached so steady-state rendering performs no additional text layout work.

#### Scenario: Every language aligns its dropdowns
- **WHEN** the user opens any top-level menu dropdown in any of the supported interface languages
- **THEN** the dropdown panel's left edge aligns with its title button's left edge

#### Scenario: Alignment holds on machines with different system UI fonts
- **WHEN** the application runs on a machine whose system UI font or font rendering differs from the development machine
- **THEN** the dropdown panels still align with their title buttons, because the anchor is measured with that machine's resolved UI font

#### Scenario: Language switch realigns immediately
- **WHEN** the interface language changes while the application is running
- **AND** the user opens a menu dropdown afterwards
- **THEN** the dropdown aligns with the newly rendered title button for the new language

### Requirement: Square-corner primary document surfaces
The application chrome SHALL render the primary source editor, visual editor, and rendered preview surfaces as square-corner rectangles with zero corner radius in every view mode where those surfaces appear. The surfaces SHALL retain their active-theme background fill, border, padding, scrollbar behavior, and existing input interactions. Rounded styling on secondary controls and content elements is outside this requirement.

#### Scenario: Source editor uses square corners
- **WHEN** the active view mode is Edit or Split Preview
- **THEN** the source editor surface is rendered with square, zero-radius corners

#### Scenario: Visual editor uses square corners
- **WHEN** the active view mode is Visual Edit
- **THEN** the visual editor surface is rendered with square, zero-radius corners

#### Scenario: Preview uses square corners
- **WHEN** the active view mode is Split Preview or Read
- **THEN** the rendered preview surface is rendered with square, zero-radius corners

#### Scenario: Existing surface chrome and behavior are preserved
- **WHEN** a square-corner primary document surface is rendered
- **THEN** its active-theme background fill, border, padding, scrolling, resizing, drag-and-drop handling, and mode-specific visibility behave as before

### Requirement: Persistent document context in the status bar
The status bar SHALL retain save-state and transient operation feedback while also presenting a compact persistent context for the active tab. The status-bar feedback region SHALL NOT repeat the Markion brand, the active tab's file name, or the unsaved-changes `*` suffix; those belong to the native window title. The status bar SHALL keep a visible character-count control for text documents. Compact chrome SHALL allow expansion and collapse of the remaining details. Standard chrome SHALL show details when space allows. All details SHALL remain accessible at constrained widths. The detailed context SHALL include the active document's character count and word count, the one-based line and column of the active caret whenever an editing surface is present, and the current named Git branch when a repository can be resolved from the active document or workspace. Character count SHALL count Unicode scalar values, including whitespace and line breaks, and word count SHALL count contiguous non-whitespace sequences. Every new user-visible label SHALL use the active interface language. Document metrics SHALL reuse per-document-version derived state, and Git discovery or refresh SHALL NOT perform filesystem or process work on the render or typing path.

#### Scenario: Active document metrics are always visible
- **WHEN** an active tab displays a document in any view mode
- **THEN** the status bar shows its character count and makes its word count available
- **AND** editing the document updates both values from the new document version

#### Scenario: Counts have defined Unicode and whitespace semantics
- **WHEN** a document contains non-ASCII text, emoji, whitespace, and line breaks
- **THEN** the character count equals the number of Unicode scalar values in the complete source
- **AND** the word count equals the number of contiguous non-whitespace source sequences

#### Scenario: Editing modes show the active caret position
- **WHEN** the active view mode is Edit, Visual Edit, or Split Preview
- **THEN** the detailed status context shows the active caret's one-based logical line and Unicode-scalar column
- **AND** a non-empty selection reports the position of its active caret end rather than always reporting the selection's lower offset

#### Scenario: Read mode omits caret position
- **WHEN** the active view mode is Read and no editing caret is presented
- **THEN** the detailed status context omits the line-and-column item
- **AND** the character count, word count, and any available Git branch remain accessible

#### Scenario: Named Git branch is shown for repository-backed context
- **WHEN** the active saved document belongs to a Git working tree with a named branch
- **THEN** the detailed status context shows that branch name
- **AND** the active document's nearest repository takes precedence over a broader workspace repository

#### Scenario: Unsaved document uses an established workspace
- **WHEN** the active document has no filesystem path but the user has established a workspace inside a Git working tree with a named branch
- **THEN** the detailed status context shows the workspace repository's branch name

#### Scenario: Unavailable branch is omitted without replacing feedback
- **WHEN** neither the active document nor established workspace belongs to a Git repository, Git HEAD is detached, or repository metadata cannot be read
- **THEN** the Git branch item is omitted
- **AND** the status bar continues to show document metrics and existing transient operation feedback without surfacing the lookup failure as an operation error

#### Scenario: Branch context follows repository changes
- **WHEN** the active document or workspace changes, or the repository switches to another named branch while Markion remains open
- **THEN** the persistent status context eventually refreshes to the branch for the current context
- **AND** a stale lookup result from an earlier document or workspace is not displayed

#### Scenario: Switching tabs updates all document context
- **WHEN** the user activates a different tab
- **THEN** counts and caret position immediately describe the newly active tab
- **AND** the Git branch item resolves from the newly active tab or its workspace fallback

#### Scenario: Persistent context coexists with transient feedback
- **WHEN** a save, export, search, formatting, error, or other existing operation updates the transient status message
- **THEN** that feedback remains visible in the status bar alongside the persistent document context
- **AND** the status bar remains a single compact row without overlapping or wrapping its items

#### Scenario: Context labels follow the active language
- **WHEN** the active interface language changes
- **THEN** the character, word, branch, line, and column labels are rendered through the localization catalog in the selected language
- **AND** document text and the branch name are displayed verbatim rather than translated

#### Scenario: Status rendering preserves typing-path caches
- **WHEN** the document is rendered repeatedly without a text-version change, or only the caret moves
- **THEN** the status bar reuses the cached document metrics for that version
- **AND** caret-only changes do not invalidate Markdown-derived state
- **AND** Git discovery and refresh do not run synchronously during rendering or text input

#### Scenario: Status feedback omits document identity
- **WHEN** the active tab has a file name and optional unsaved changes
- **THEN** the status-bar feedback region does not contain the Markion brand prefix, that file name, or the unsaved-changes `*` suffix
- **AND** save-state tokens and transient operation messages remain visible in that region

#### Scenario: Draft, destination and conflict are distinguishable
- **WHEN** an untitled tab is clean or has a recovery snapshot
- **THEN** it is presented as a draft and SHALL NOT be described as saved to a destination
- **AND** a named tab distinguishes unsaved edits, saved content and a missing or modified disk file even after undo
- **AND** the destination state remains separate from synchronization and operation feedback

#### Scenario: Optional tools do not crowd the writing row
- **WHEN** synchronization is unconfigured and AI is disabled and idle
- **THEN** their setup buttons are absent from the status row and setup remains available elsewhere
- **AND** a connected workspace retains synchronization actions and running AI tasks remain reachable

### Requirement: Help menu external links

The Help menu SHALL offer a "Report an Issue" item and an "Online Documentation" item, positioned between the update check and the About action, in both menu surfaces the application renders: the in-window menu bar dropdown and the native OS menu bar. Invoking "Report an Issue" SHALL open `https://github.com/willmove/markion/issues/new` and invoking "Online Documentation" SHALL open `https://github.com/willmove/markion#readme` — each in the system default browser via the platform shell, never inside an embedded web view, and the application SHALL keep running normally afterwards. Both items SHALL be pointer-driven with no keyboard shortcuts and no shortcut-reference entries. Invoking either item from the in-window dropdown SHALL dismiss the open menu. Both item labels SHALL be routed through the localization layer and render in the active language like every other menu item.

#### Scenario: Report an Issue opens the issue tracker in the browser

- **WHEN** the user chooses "Report an Issue" from the Help menu (in-window dropdown or native menu bar)
- **THEN** the system default browser opens the project's new-issue page (`https://github.com/willmove/markion/issues/new`)
- **AND** the application renders no embedded web content and continues running normally

#### Scenario: Online Documentation opens the documentation home in the browser

- **WHEN** the user chooses "Online Documentation" from the Help menu (in-window dropdown or native menu bar)
- **THEN** the system default browser opens the project's documentation home (`https://github.com/willmove/markion#readme`)
- **AND** the application renders no embedded web content and continues running normally

#### Scenario: Invoking an external link closes the in-window dropdown

- **WHEN** the user clicks either external-link item in the open in-window Help dropdown
- **THEN** the dropdown closes and no menu item stays highlighted

#### Scenario: External link labels follow the active language

- **WHEN** the interface language is switched
- **THEN** both external-link item labels re-render in the new language in the in-window menu bar and in the reinstalled native menu bar

### Requirement: About Markion dialog invites a GitHub star

The About Markion dialog SHALL show a short localized invitation after the product description asking users who find Markion useful to star the project, followed immediately by a clickable GitHub link targeting `https://github.com/willmove/markion`. The invitation SHALL NOT replace the existing title, version, product description, project-website link, GitHub repository link, or confirmation control. The star link SHALL be visually identifiable as an interactive link; pointer activation SHALL open that exact HTTPS destination in the system default browser through the platform shell. Link activation SHALL NOT render embedded web content, stop the application, or dismiss the About dialog. User-facing invitation and star-link labels SHALL follow the active interface language; the literal repository URL SHALL remain unchanged and SHALL be displayed verbatim.

#### Scenario: About dialog shows the star invitation above the official project links

- **WHEN** the user opens About Markion from either Help-menu surface
- **THEN** the dialog shows the product description, then a localized star invitation, then a GitHub star link targeting `https://github.com/willmove/markion`
- **AND** the existing project-website and GitHub repository links remain below that star link
- **AND** the star URL is visually identifiable as an interactive link

#### Scenario: Star link opens the repository in the system browser

- **WHEN** the user activates the GitHub star link in the About dialog
- **THEN** the system default browser opens exactly `https://github.com/willmove/markion`
- **AND** Markion renders no embedded web content and continues running
- **AND** the About dialog remains open until the user explicitly dismisses it

#### Scenario: Star invitation follows the active language

- **WHEN** the About dialog is opened after the interface language changes
- **THEN** the star invitation and star-link label render in the active language
- **AND** the star-link HTTPS URL is displayed verbatim rather than translated

### Requirement: File paths SHALL be presented and persisted in platform-normal form

File paths shown to the user, written to the clipboard, or persisted in session state SHALL be in platform-normal form — on Windows, drive-rooted paths SHALL NOT carry the extended-length verbatim prefix (`\\?\`), and network paths SHALL NOT carry the `\\?\UNC\` form (they use `\\server\share\...`). Paths attached to opened content (document tabs, image tabs), the workspace root, file-tree entries, and recent-files entries SHALL all be in normal form, so that any surface reading them — copy actions, status feedback, reveal-in-file-manager, session persistence — presents the normal form. A path that genuinely requires the extended-length syntax (e.g. longer than the classic Windows path limit) MAY retain the verbatim form, since correct file access takes precedence over cosmetic presentation.

#### Scenario: Copy File Path omits the verbatim prefix

- **WHEN** the user copies the path of a file that was opened from the file tree, restored from a saved session, or opened from the recent-files list on Windows
- **THEN** the clipboard receives the drive-rooted path without the `\\?\` prefix (e.g. `C:\Workspace\Vaults\articles\AGENTS.md`)
- **AND** the status feedback following the copy shows the same normal-form path

#### Scenario: Reveal in File Manager uses a normal-form path

- **WHEN** the user reveals an opened file in the system file manager on Windows
- **THEN** the path handed to the file manager and shown in the feedback message is in normal form, without the `\\?\` prefix

#### Scenario: Paths attached to opened content stay in normal form

- **WHEN** a file is opened from the file tree, restored from a saved session, or opened from the recent-files list
- **THEN** the tab's stored path and the workspace root are in normal form
- **AND** tab dedupe and workspace-containment checks continue to treat the same file as the same file (case and symlink differences on Windows resolve to one identity)

#### Scenario: Legacy verbatim session entries are healed on load

- **WHEN** a session persisted by an earlier version contains `\\?\`-prefixed open-file, active-file, workspace-root, or recent-file entries
- **THEN** loading that session converts the entries to normal form wherever the shortened path is equivalent, before any tab, workspace, or recent list is built from them
- **AND** the next session save persists the healed normal-form paths

#### Scenario: Paths requiring extended-length syntax keep working

- **WHEN** a path exceeds the classic Windows path limit or otherwise requires verbatim syntax, so that removing the prefix would not yield an equivalent path
- **THEN** the verbatim form is retained for file access rather than stripped unconditionally
- **AND** open, save, and reveal operations on such a path continue to succeed

### Requirement: Local WeChat publishing workspace action
The application SHALL expose a localized action in its Export menu for opening the active document in the local WeChat publishing workspace. The action SHALL use the platform default browser, SHALL report successful launch and launch failures through localized in-app status feedback, and SHALL remain available for untitled and empty documents. Invoking it SHALL take a snapshot only and SHALL NOT save or mutate the document, change its active tab or view mode, or disturb document selection and versioned derived-state cache identity.

#### Scenario: Export menu launches the local workspace
- **WHEN** the user activates the WeChat publishing workspace item in the Export menu
- **THEN** Markion creates a publishing snapshot and asks the operating system to open its local session URL in the default browser
- **AND** shows localized in-app feedback that the publishing workspace was opened

#### Scenario: Launch preserves editor state
- **WHEN** the workspace action is invoked for an active document
- **THEN** the active tab, view mode, selection, text, dirty state, document version, and already-derived cache identities remain unchanged

#### Scenario: Browser launch failure is visible
- **WHEN** a publishing session is created but the operating system cannot open its URL
- **THEN** Markion revokes that unused session
- **AND** shows a localized status explaining that the browser could not be opened

#### Scenario: Session setup failure is visible
- **WHEN** the local workspace assets are missing or the loopback service cannot start securely
- **THEN** Markion does not open a partial or unauthenticated workspace
- **AND** shows a localized actionable error while the editor remains usable

### Requirement: Markdown Reference overlay tutorial link

The Markdown Reference overlay SHALL present a Kenhuang Markdown tutorial link at the top of the overlay, immediately below the overlay title and above the scrollable syntax-reference body, so the link remains visible without scrolling. The destination SHALL be `https://kenhuang.com/markdown/` when the active interface language is Simplified Chinese or Traditional Chinese, and `https://kenhuang.com/en/markdown/` for every other supported interface language. The URL SHALL be visibly identifiable as an interactive link. Pointer activation SHALL open that exact HTTPS destination in the system default browser through the platform shell. Link activation SHALL NOT render embedded web content, fetch tutorial HTML into the overlay, stop the application, mutate document text, dirty state, undo history, or derived Markdown caches, or implicitly dismiss the overlay.

#### Scenario: Tutorial link sits above the syntax body

- **WHEN** the user opens Help → Markdown Reference
- **THEN** a Kenhuang Markdown tutorial link appears below the overlay title
- **AND** the link is above the scrollable syntax-reference sections
- **AND** the existing syntax examples remain present below the link

#### Scenario: Chinese interface opens the Chinese tutorial

- **WHEN** the active interface language is Simplified Chinese or Traditional Chinese and the user activates the tutorial link
- **THEN** the system default browser opens exactly `https://kenhuang.com/markdown/`
- **AND** Markion renders no embedded web content and continues running
- **AND** the Markdown Reference overlay remains open

#### Scenario: Non-Chinese interface opens the English tutorial

- **WHEN** the active interface language is English, Japanese, French, German, or Spanish and the user activates the tutorial link
- **THEN** the system default browser opens exactly `https://kenhuang.com/en/markdown/`
- **AND** Markion renders no embedded web content and continues running
- **AND** the Markdown Reference overlay remains open

#### Scenario: Tutorial link does not mutate documents

- **WHEN** the user activates the tutorial link and later dismisses Markdown Reference
- **THEN** the active tab's text, dirty flag, undo history, view mode, and derived Markdown caches are unchanged

### Requirement: Chrome layout persists across launches
The editor SHALL remember the last desktop chrome geometry and restore it on the next launch: the windowed size and screen position, whether the window was maximized, the sidebar column width, and the Split Preview editor/preview split ratio. Restoration of window bounds SHALL occur when the window is created, so the first frame uses the saved rectangle rather than the built-in centered default (1180×760). Fullscreen SHALL NOT be persisted; while the window is fullscreen the last windowed or maximized snapshot SHALL be kept. Preferences reset SHALL NOT clear this chrome geometry. Missing, non-numeric, or out-of-range values SHALL fall back to the built-in defaults (centered 1180×760 window, sidebar width 230, split ratio 0.5) without preventing startup. A saved window rectangle that does not intersect any current display SHALL be replaced by a windowed window of the clamped saved size (or the default size) centered on the primary display. Sidebar width SHALL clamp to the existing 150–480 logical-pixel range and the split ratio SHALL clamp to the existing 0.15–0.85 range. Writes during live resize or divider drag SHALL be deferred until the gesture settles; a clean window close SHALL persist the last geometry. Applying or persisting chrome geometry MUST NOT mutate document text, increment a document version, or recompute per-version derived Markdown caches.

#### Scenario: Window size and position restore on launch
- **WHEN** the previous run recorded a windowed origin and size that still intersects a connected display
- **THEN** the next launch opens the window at that origin and size on the first frame

#### Scenario: Maximized state restores
- **WHEN** the previous run left the window maximized and recorded restore bounds
- **THEN** the next launch opens the window maximized
- **AND** those restore bounds remain available if the user later restores the window

#### Scenario: Sidebar width and split ratio restore
- **WHEN** the previous run recorded a sidebar width and a Split Preview split ratio
- **THEN** the next launch applies those values to the sidebar column and the editor/preview divider

#### Scenario: Off-screen bounds are recentered
- **WHEN** the recorded window rectangle does not intersect any current display
- **THEN** the editor opens a windowed window centered on the primary display
- **AND** startup still succeeds

#### Scenario: Missing or invalid layout uses defaults
- **WHEN** no chrome geometry has been recorded, or a recorded field is missing or invalid
- **THEN** the editor uses the built-in default window (centered 1180×760), sidebar width 230, and split ratio 0.5 for each missing or invalid field
- **AND** the editor starts normally

#### Scenario: Preferences reset leaves chrome geometry in place
- **WHEN** the user confirms Reset Preferences
- **THEN** theme, language, and other `config.toml` preferences reset as today
- **AND** the persisted window bounds, sidebar width, and split ratio are left unchanged

#### Scenario: Layout persistence does not touch document caches
- **WHEN** the editor writes or restores chrome geometry
- **THEN** no open document’s text, version, or per-version derived Markdown caches change

### Requirement: Markdown auto-pair is a General preference
The Preferences panel General tab SHALL expose a Markdown auto-pair toggle. The choice SHALL persist as a boolean `markdown_auto_pair` in `config.toml` (default `true`; missing or non-boolean values degrade to `true`). Toggling SHALL apply to the next typed delimiter without restarting, SHALL NOT mutate document text or increment document version, and SHALL be restored by the preference reset action.

#### Scenario: General tab shows the toggle
- **WHEN** the Preferences panel is open on the General tab
- **THEN** a Markdown auto-pair control is present and reflects the persisted value

#### Scenario: Turning auto-pair off is immediate
- **WHEN** the user disables Markdown auto-pair
- **THEN** the next typed `*` in an editing surface inserts only `*`
- **AND** document version and derived Markdown caches are unchanged by the preference change

### Requirement: Open in-window menus track top-level pointer movement
The in-window menu bar SHALL switch the visible dropdown to a different top-level menu when the pointer moves over that menu title while any top-level dropdown is already open. Pointer movement over top-level titles MUST NOT open a dropdown when no menu session is active. Existing click toggle and click-outside dismissal behavior SHALL remain available.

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

### Requirement: Active document tab connects to the document workspace
When more than one document tab is open, the application chrome SHALL render the document-tab controls over the document workspace rather than over the sidebar. Each document tab SHALL have rounded upper corners and square lower corners. The active tab SHALL use the active theme's document-surface fill, SHALL have no visible lower boundary separating it from the workspace, and SHALL visually connect to the shared source, visual-edit, split-preview, or read workspace below. Inactive tabs SHALL remain visually separated from that workspace. The treatment SHALL use existing active-theme palette values and SHALL preserve all existing tab actions and state indicators.

#### Scenario: Tabs align with the workspace when the sidebar is visible
- **WHEN** multiple document tabs and the sidebar are visible
- **THEN** the document-tab controls begin at the document-workspace boundary rather than above the sidebar
- **AND** resizing the sidebar keeps the tab controls aligned with that boundary

#### Scenario: Active tab opens into every document view mode
- **WHEN** a tab is active in Edit, Visual Edit, Split Preview, or Read mode
- **THEN** the tab has rounded upper corners and square lower corners
- **AND** its background continues into the shared document workspace without a lower border or accent line separating them
- **AND** in Split Preview the connection identifies both source and preview panes as content of the same active tab

#### Scenario: Inactive tabs remain distinct
- **WHEN** multiple tabs are visible
- **THEN** every inactive tab retains a visible boundary and subdued theme styling
- **AND** only the active tab appears connected to the document workspace

#### Scenario: Tab chrome follows the active theme
- **WHEN** the user switches among light, dark, or custom themes while multiple tabs are open
- **THEN** the active tab, inactive tabs, tab-band segments, borders, text, hover states, and workspace connection use the corresponding existing theme palette values

#### Scenario: Single-tab layout remains unchanged
- **WHEN** only one document tab is open
- **THEN** neither the document tab bar nor its sidebar-alignment segment is rendered
- **AND** no tab-band height or spacing is added to the workspace

#### Scenario: Existing tab interactions are preserved
- **WHEN** the user switches or closes a tab, creates a new tab, or views a dirty document tab
- **THEN** the existing click targets, close behavior, new-tab action, dirty marker, keyboard navigation, and per-tab document state behave as before

### Requirement: About Markion dialog exposes official project links

The About Markion dialog SHALL retain its localized title, running version, product description, and explicit confirmation control while presenting two official project links in this order: the project website `https://markion.app`, followed by the GitHub repository `https://github.com/willmove/markion`. Each URL SHALL be visibly identifiable as an interactive link and pointer activation SHALL open that exact HTTPS destination in the system default browser through the platform shell. Link activation SHALL NOT render embedded web content, stop the application, or implicitly dismiss the About dialog. User-facing labels SHALL follow the active interface language, the literal URLs SHALL remain unchanged, and the dialog SHALL derive its surface, text, border, link, hover, and control colors from the active theme palette.

#### Scenario: About dialog presents the website above GitHub

- **WHEN** the user opens About Markion from either Help-menu surface
- **THEN** the dialog shows the running version and product description
- **AND** a project-website link targeting `https://markion.app` appears above a GitHub link targeting `https://github.com/willmove/markion`
- **AND** both URLs are visually identifiable as interactive links

#### Scenario: Project website opens in the system browser

- **WHEN** the user activates the `https://markion.app` link in the About dialog
- **THEN** the system default browser opens exactly `https://markion.app`
- **AND** Markion renders no embedded web content and continues running
- **AND** the About dialog remains open until the user explicitly dismisses it

#### Scenario: GitHub repository opens in the system browser

- **WHEN** the user activates the `https://github.com/willmove/markion` link in the About dialog
- **THEN** the system default browser opens exactly `https://github.com/willmove/markion`
- **AND** Markion renders no embedded web content and continues running
- **AND** the About dialog remains open until the user explicitly dismisses it

#### Scenario: About dialog labels follow the active language

- **WHEN** the About dialog is opened after the interface language changes
- **THEN** its title, version label, product description, project-website label, GitHub label, and confirmation control render in the active language
- **AND** both HTTPS URLs are displayed verbatim rather than translated

#### Scenario: About dialog follows the active theme

- **WHEN** the About dialog is opened under a light or dark theme
- **THEN** its surface, text, border, link, hover, and confirmation-control colors remain readable and visually consistent with that active theme

#### Scenario: Confirmation dismisses the About dialog

- **WHEN** the user activates the dialog's localized confirmation control
- **THEN** the About dialog closes without changing the document, preferences, or application lifecycle

### Requirement: Workspace chrome SHALL expose one stateful backup-and-sync entry
Connected workspace chrome SHALL provide one compact Backup and Sync entry group containing a consumer-facing state summary and at most one context-sensitive primary action. The summary SHALL open a transient Backup and Sync center; a safe routine Sync Now action SHALL remain executable with one activation from chrome. The Files surface SHALL NOT repeat another Sync/Sync Now pair, and synchronization SHALL NOT occupy a persistent workspace sidebar tab. The entry SHALL not interfere with workspace switching or root-drop gestures. The existing active-document Git branch indicator SHALL retain its document-first semantics; workspace synchronization SHALL identify its own repository and SHALL not retarget when that indicator changes. Compact layout SHALL preserve existing document metrics/feedback and use text/icons as well as color.

#### Scenario: Routine sync requires one ordinary action
- **WHEN** a configured personal-notes workspace has only eligible changes
- **THEN** activating the entry's Sync Now action starts synchronization without opening a mandatory form or repository dashboard

#### Scenario: User opens synchronization details
- **WHEN** the user activates the state summary instead of its current primary action
- **THEN** a transient Backup and Sync center opens without changing the persistent Files/Outline navigation state

#### Scenario: Active document belongs to a different repository
- **WHEN** the active-document branch indicator refers to another repository
- **THEN** workspace sync remains visibly bound to its configured repository and does not borrow the document's target

#### Scenario: Window is narrow
- **WHEN** the existing status row and new sync information cannot fit in full
- **THEN** optional detail collapses without overlapping controls, removing essential error state, or wrapping the persistent status into uncontrolled rows

### Requirement: Backup and Sync details SHALL separate ordinary tasks from advanced Git tools
The transient Backup and Sync center SHALL default to the current consumer-facing state, human-readable sync location, last confirmed time, local items waiting to synchronize, updates from another device, one primary action, sync activity, version history, and settings. It SHALL NOT expose raw branch/upstream/path data, status codes, staged/unstaged layers, commit topology, or Commit Locally, Check Remote, Pull Updates, and Push Commits at equal prominence. Those details and actions SHALL remain available under an explicit Advanced Git disclosure together with complete repository changes, outgoing commit inspection, bounded recent history and file diffs.

Text/Markdown inspection SHALL expose source differences; image/binary inspection SHALL show available previews/metadata. Per-file Version History SHALL also be reachable from the file/tree/tab context. Historical content SHALL support Save a Copy without resetting the branch. Oversized content SHALL degrade to metadata/external inspection. The application menu SHALL expose ordinary Backup and Sync actions first and nest transport-specific commands under Advanced Git Tools. Actions SHALL integrate with existing command/shortcut registration without conflicting default bindings.

#### Scenario: User inspects an outgoing commit
- **WHEN** the user expands Advanced Git details and opens outgoing-history details
- **THEN** the app shows that commit's affected paths including paths outside the notes policy, and supports bounded file inspection

#### Scenario: Routine center opens
- **WHEN** a user opens the center for a healthy connected workspace
- **THEN** the first view explains whether notes are synchronized and the next ordinary action without requiring commit, branch, remote, staging, fetch, pull, or push terminology

#### Scenario: User requests one file's history
- **WHEN** the user invokes Version History from a note's file, tree, or tab context
- **THEN** the app opens bounded history for that file without requiring navigation to Advanced Git details

#### Scenario: Diff exceeds presentation limit
- **WHEN** a selected file exceeds the bounded text-diff limit
- **THEN** the app reports the limit and exposes metadata or external inspection without reading/rendering unbounded content

#### Scenario: User saves historical content as a copy
- **WHEN** the user selects a historical file and chooses a new destination
- **THEN** the app writes through normal destination checks/admission without resetting HEAD or silently replacing current content

### Requirement: Stable typewriter positioning in small viewports

Typewriter mode SHALL keep the active row stable during consecutive typing in small editable viewports, including short documents, newline insertion, and IME composition. Once current geometry centers an unchanged caret row, subsequent refinement frames SHALL NOT move it away and back. A new row SHALL converge without alternating between incompatible scroll targets. Presentation-only scrolling SHALL preserve document state and per-version caches.

#### Scenario: Consecutive input in a short document
- **WHEN** typewriter mode is enabled in a small window and the user types into an initially empty document
- **THEN** characters on the same visual row do not cause the page to jump away from its centered position
- **AND** intermediate refinement frames preserve the centered row once current geometry is available

#### Scenario: Newline followed by IME composition
- **WHEN** the user inserts a newline in a short document and composes and commits text on the new row
- **THEN** the row converges to the viewport center without back-and-forth displacement
- **AND** the centering operation does not mutate text, undo history, or derived caches

#### Scenario: Small viewport with wrapped content
- **WHEN** the active paragraph wraps across multiple visual rows in a small viewport
- **THEN** typewriter centering follows the active row and remains stable across unchanged frames
- **AND** manual scrolling remains possible until the next caret activity

### Requirement: Visual Edit focus presentation
In Visual Edit, focus mode SHALL keep the current caret-owning source-backed block at normal opacity and visibly dim all other blocks, including rich prose, nested list/quote leaves, tables, code, rendered atoms, and conservative source islands. Ownership SHALL follow the canonical caret endpoint of a selection and the existing unique visual caret mapping at block boundaries and document end. Disabling focus mode SHALL restore normal opacity to every row. Read and Split Preview rendered panes SHALL retain their normal presentation.

#### Scenario: Focus follows the Visual Edit caret
- **WHEN** focus mode is enabled and the caret moves between Visual Edit paragraphs by pointer or keyboard
- **THEN** the newly current paragraph renders at normal opacity and the previous paragraph becomes dimmed
- **AND** a selection uses its caret endpoint rather than keeping every selected block bright

#### Scenario: Structured and conservative content respects focus
- **WHEN** focus mode is enabled in a Visual Edit document containing quoted/list leaves, tables, code, rendered atoms, or conservative source islands
- **THEN** the caret-owning row remains at normal opacity and other rows are dimmed regardless of their rendering branch

#### Scenario: Focus toggles and context changes are presentation only
- **WHEN** focus mode is toggled or the active tab, caret, selection, or editable view changes
- **THEN** Visual Edit focus presentation reflects the current preference and active document caret
- **AND** a focus-only change does not alter source text, dirty state, undo history, document version, shared derived Markdown caches, or cached source text

#### Scenario: Disabled mode and preview are unchanged
- **WHEN** focus mode is disabled or content is displayed in Read or the rendered pane of Split Preview
- **THEN** content retains normal opacity

#### Scenario: Boundary and empty-document caret
- **WHEN** the Visual Edit caret is at a shared row boundary, the document end, or in an empty document
- **THEN** focus presentation uses the same unique row ownership as caret painting without out-of-range access

### Requirement: Shortcut reference lives in the Preferences panel
The keyboard-shortcut reference SHALL be presented as a Shortcuts tab inside the Preferences panel, keeping the platform tabs and category sidebar layout. The standalone shortcut modal SHALL be removed, and the Help menu SHALL no longer contain a Keyboard Shortcuts item. The `ShowShortcuts` action (default F1) SHALL open the Preferences panel directly on the Shortcuts tab.

#### Scenario: Preferences panel exposes a Shortcuts tab
- **WHEN** the user opens the Preferences panel
- **THEN** a General tab and a Shortcuts tab are available, and the Shortcuts tab shows the categorized shortcut reference with platform tabs

#### Scenario: Help menu no longer lists Keyboard Shortcuts
- **WHEN** the user opens the Help menu
- **THEN** no Keyboard Shortcuts item is present and the About item remains

#### Scenario: F1 opens the Shortcuts tab
- **WHEN** the user invokes the ShowShortcuts action
- **THEN** the Preferences panel opens with the Shortcuts tab active

### Requirement: Menu shortcut labels reflect effective bindings
In-window menu items that display a shortcut hint SHALL render the action's effective binding — the curated default label when unmodified, or a formatted label derived from the user's override. Labels SHALL update in the same session when an override is set, reset, or cleared.

#### Scenario: Menu shows an overridden binding
- **WHEN** an action has an override and the user opens its menu
- **THEN** the item's shortcut hint shows the override binding formatted for the current platform

#### Scenario: Menu label follows a reset
- **WHEN** an override is removed via per-action reset or preferences reset
- **THEN** the menu item's shortcut hint returns to the curated default label

### Requirement: Find / Replace overlay SHALL be movable within the window
The Find / Replace overlay SHALL provide a visible move grip. Dragging the grip with the left mouse button SHALL move the whole overlay with the pointer. Fields, toggles, and buttons inside the overlay SHALL keep their existing mouse behavior and SHALL NOT start a move. The overlay SHALL first appear at its default upper-right position; after a move, closing and reopening the overlay in the same session SHALL reopen it at the moved position. The moved position SHALL NOT be persisted across launches. The whole overlay SHALL stay inside the window: positions SHALL be clamped while dragging and whenever the window size changes. Double-clicking the grip SHALL return the overlay to its default position. The grip's tooltip SHALL be localized in every supported UI language. Moving the overlay SHALL NOT change workspace layout and SHALL NOT mutate document text, dirty state, undo history, document version, or derived Markdown caches.

#### Scenario: Dragging the grip moves the overlay
- **WHEN** the Find / Replace overlay is visible and the user drags its grip to another point in the window
- **THEN** the overlay follows the pointer and stays where the drag ends
- **AND** the tab bar, editor pane, preview pane, and status bar keep their layout positions
- **AND** the document text, version, dirty state, and undo history are unchanged

#### Scenario: Overlay controls do not start a move
- **WHEN** the user presses and drags on a find or replace field, a toggle, or a button inside the overlay
- **THEN** the overlay does not move
- **AND** that control behaves as it did before this change (for example, a field drag selects text)

#### Scenario: Moved position is kept for the session only
- **WHEN** the user moves the overlay, closes it, and opens Find or Replace again
- **THEN** the overlay reopens at the moved position
- **AND** after the application restarts, the overlay opens at its default upper-right position

#### Scenario: Overlay cannot leave the window
- **WHEN** the user drags the grip past a window edge, or shrinks the window while the overlay sits near an edge
- **THEN** the whole overlay remains inside the window

#### Scenario: Double-clicking the grip resets the position
- **WHEN** the overlay has been moved and the user double-clicks its grip
- **THEN** the overlay returns to its default upper-right position

### Requirement: Document overlay presentation uses active theme and viewport bounds
Document overlay surfaces introduced or repositioned by `anchor-visual-editing-overlays` SHALL use the active theme palette and GPUI anchored positioning with viewport clamping. Overlay positioning and visibility SHALL NOT change document layout, text, selection, version, history, dirty state, or derived caches.

#### Scenario: Dark theme and constrained viewport
- **WHEN** a document overlay opens in a dark theme or near a viewport edge
- **THEN** text, borders, backgrounds, and controls remain readable and the overlay stays within the usable viewport
- **AND** no document row is inserted, resized, or reparsed to accommodate the overlay

### Requirement: Wayland windows request the decorations they can actually get
On a Wayland session the main window SHALL request client-side decorations, so the decoration mode the platform reports reflects what the compositor applies instead of an unnegotiated default that no compositor honors. On every other backend the window SHALL keep the platform's default decoration request.

#### Scenario: A compositor without the decoration protocol reports client-side decorations
- **WHEN** the main window opens on a Wayland compositor that does not implement `zxdg_decoration_manager_v1` (GNOME/Mutter, as on Ubuntu 26.04)
- **THEN** the window reports client-side decorations and the in-window window-control cluster renders

#### Scenario: A compositor that grants server-side decorations keeps its native title bar
- **WHEN** a Wayland compositor answers the client-side request by granting server-side decorations
- **THEN** the window reports server-side decorations and the menu bar renders without the control cluster

#### Scenario: Non-Wayland backends keep their default request
- **WHEN** the main window opens on macOS, Windows, or an X11 session
- **THEN** the decoration request is the platform default and the native title bar is unchanged

### Requirement: Client-side window controls when the platform requires them
The in-window menu bar SHALL render minimize, maximize/restore, and close controls at its right end, and SHALL expose its free space as a window drag region, whenever the platform reports client-side decorations. Platforms reporting server-side decorations (macOS, Windows, X11 sessions, Wayland compositors that grant server-side decorations) SHALL render the menu bar unchanged. Each control SHALL be rendered only when the platform reports it as supported, defaulting to rendered when the platform is silent. Minimize SHALL call the platform minimize API and maximize/restore SHALL toggle the platform maximize state; close SHALL follow the same unsaved-changes guard as the native window close. Window dragging SHALL begin only after the pointer moves past a small threshold from the press origin so clicks still complete, and a double-click on the drag region SHALL toggle maximize. All control tooltips SHALL be routed through the localization layer.

#### Scenario: Controls appear when the compositor requires client-side decorations
- **WHEN** the main window opens on a Wayland compositor that does not provide server-side decorations (GNOME/Mutter, as on Ubuntu 26.04)
- **THEN** minimize, maximize/restore, and close buttons are visible at the right end of the in-window menu bar
- **AND** the window can be moved by dragging the menu bar's free space and maximized/restored by double-clicking that space

#### Scenario: Server-side-decorated platforms are unchanged
- **WHEN** the platform reports server-side decorations (macOS, Windows, an X11 session, or a Wayland compositor that granted them)
- **THEN** the in-window menu bar renders exactly as before, with no window-control cluster and no drag region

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

### Requirement: Rounded window silhouette on client-side-decorated sessions
Where the platform reports client-side decorations, the main window SHALL paint a rounded-rectangle silhouette with the desktop visible through the corner pixels, and SHALL outline that silhouette with a hairline border. The corner radius SHALL be zero when the window is maximized or fullscreen, and each edge the compositor reports as tiled SHALL have its two corners squared. Platforms reporting server-side decorations SHALL render the window chrome unchanged. No painted background or hover surface SHALL extend outside the rounded silhouette.

#### Scenario: Floating window on GNOME Wayland is rounded
- **WHEN** the main window is floating on a Wayland compositor that requires client-side decorations
- **THEN** all four corners are rounded at the desktop's window radius and the desktop shows through the corner pixels
- **AND** a hairline outline follows the rounded silhouette

#### Scenario: Maximized and fullscreen windows are square
- **WHEN** the window is maximized or fullscreen
- **THEN** all four corners are square

#### Scenario: Tiled edges are square
- **WHEN** the compositor reports the window as tiled on one or more edges
- **THEN** the corners on each tiled edge are square while the remaining corners stay rounded

#### Scenario: Server-side-decorated platforms are unchanged
- **WHEN** the platform reports server-side decorations (macOS, Windows, an X11 session, or a Wayland compositor that granted them)
- **THEN** the window chrome renders exactly as before, with square client-painted backgrounds and no outline overlay

#### Scenario: Corner-adjacent controls respect the silhouette
- **WHEN** the pointer hovers the client-side close button or the first menu button on a rounded window
- **THEN** the hover background stays inside the rounded silhouette

### Requirement: Native window title shows the active file name
The editor SHALL present the active tab's file name in the native window title immediately after the Markion brand text that follows the window logo. The caption SHALL be the string `Markion - {tab_title}`, where `{tab_title}` is the same title the document tab strip uses (the path's file name, or `Untitled.md` when the tab has no filesystem path). When the active tab is a document with unsaved changes, the caption SHALL append a space and `*` after the file name. Image tabs SHALL use the image file name and SHALL NOT append a dirty suffix. The editor SHALL update the native window title when the active tab, its title, or its dirty state changes. Applying an unchanged caption SHALL NOT force a redundant platform title update. Computing or applying the window title SHALL NOT reparse Markdown, invalidate per-document-version derived caches, or recompute syntax highlighting.

#### Scenario: Saved document name appears after the brand
- **WHEN** the active tab is a saved Markdown document named `notes.md` with no unsaved changes
- **THEN** the native window title is `Markion - notes.md`

#### Scenario: Untitled document uses the tab title
- **WHEN** the active tab has no filesystem path
- **THEN** the native window title is `Markion - Untitled.md` when the document is clean
- **AND** `Markion - Untitled.md *` when the document is dirty

#### Scenario: Unsaved changes mark the title
- **WHEN** the active document tab has unsaved changes
- **THEN** the native window title ends with the file name, a space, and `*`
- **AND** a successful save that clears dirty state removes that suffix

#### Scenario: Image tabs show the file name without a dirty suffix
- **WHEN** the active tab is a read-only image file named `photo.png`
- **THEN** the native window title is `Markion - photo.png`
- **AND** the caption does not include a `*` suffix

#### Scenario: Switching tabs updates the native title
- **WHEN** the user activates a different tab
- **THEN** the native window title immediately uses that tab's title and dirty state

#### Scenario: Title updates do not disturb derived caches
- **WHEN** the window title is applied because the active tab, file name, or dirty flag changed
- **THEN** preview blocks, outline, stats, line count, syntax highlighting, and cached text handles are not recomputed as a result of the title update

### Requirement: Sidebar toggle shortcut is ergonomic and documented
The editor SHALL bind the sidebar visibility toggle to Ctrl+Shift+B on Windows/Linux and Cmd+Shift+B on macOS. The Help -> Keyboard Shortcuts reference SHALL document that shortcut consistently with the active platform-specific shortcut table.

#### Scenario: Sidebar toggle uses platform shortcut
- **WHEN** the user presses Ctrl+Shift+B on Windows/Linux or Cmd+Shift+B on macOS
- **THEN** the sidebar visibility toggles

#### Scenario: Sidebar shortcut avoids bold conflict
- **WHEN** the user presses Ctrl+B on Windows/Linux or Cmd+B on macOS
- **THEN** the editor applies bold formatting instead of toggling the sidebar

### Requirement: macOS translucency uses behind-window blur, higher tint opacity, and a unified title bar
On macOS in translucent Compact mode, the window backdrop SHALL use `NSVisualEffectMaterial::UnderWindowBackground` with behind-window blending and an elevated theme-tint opacity. The topmost title bar above document tabs SHALL share that backdrop and surface tint while retaining traffic lights, active title, drag, double-click, and fullscreen collapse, reverting to solid theme surfaces when translucency is off or Standard mode is active.

#### Scenario: macOS Compact mode renders a subtle frosted backdrop including the top bar
- **WHEN** Markion runs on macOS in Compact mode with translucency enabled
- **THEN** the topmost title bar above the document tabs, the Compact toolbar/tab row, the side panes, and the status bar share the same blurred backdrop and elevated macOS theme-tint opacity
- **AND** primary document surfaces remain opaque

#### Scenario: macOS title bar keeps native controls and title behavior
- **WHEN** the user views, drags, double-clicks, or enters fullscreen on a macOS window
- **THEN** the topmost title bar displays the active document title alongside native traffic lights, drags and double-clicks the window normally, and collapses cleanly in fullscreen while keeping dropdown menus and overlays aligned

#### Scenario: Disabling translucency or using Standard mode restores solid surfaces
- **WHEN** the user disables Compact translucency or switches to Standard mode on macOS
- **THEN** the topmost title bar and secondary chrome immediately return to opaque theme surfaces

### Requirement: Workspace sidebars adapt to available width

In both Compact and Standard chrome, Markion SHALL derive the left sidebar and detached Outline layout from the usable workspace width during window resizing. It SHALL use the preferred widths when they fit, reduce docked widths toward their existing minima to reserve space for the document, and collapse the detached Outline first when both minimum widths cannot fit. It SHALL also collapse the last pane if its minimum width cannot fit. Collapsed panes and their dividers SHALL give their space to the workspace. The width budget SHALL account for interface zoom and space occupied by a docked AI panel.

#### Scenario: Both enabled panes respond to a shrinking window
- **WHEN** the user drags a wide window with Files and a detached Outline to progressively narrower widths
- **THEN** the visible panes fit the space available beside the document
- **AND** the detached Outline collapses before the left pane
- **AND** a narrower window collapses the left pane and gives the document the entire remaining workspace width

#### Scenario: Expanding restores the requested layout
- **WHEN** space returns after automatic compression or collapse
- **THEN** enabled panes dock again as space permits and recover their saved widths when space allows
- **AND** panes the user closed manually stay closed
- **AND** neither automatic width changes nor collapse overwrite the saved preferred widths or visibility

#### Scenario: A collapsed sidebar remains accessible
- **WHEN** the user invokes the existing control for Files or Outline and the requested pane cannot dock
- **THEN** the pane opens over the workspace on its configured side without reducing document width further
- **AND** Escape dismisses that temporary pane without changing the saved visibility setting
- **AND** widening the window sufficiently docks the pane again

#### Scenario: Resizing preserves the document and sidebar context
- **WHEN** an open document moves between wide and narrow workspace layouts
- **THEN** its selection, text, version, dirty state, undo history and per-version derived Markdown caches are preserved
- **AND** the left sidebar restores its selected tab and both panes retain their navigation state
- **AND** a pending file-name input remains reachable if the file tree collapses

### Requirement: Accessible mode and document tab controls
Visible view-mode and document-tab controls SHALL expose their names and active state to desktop assistive technology. Names for application commands SHALL follow the current interface language. Assistive activation SHALL use the same handlers as pointer activation, including the unsaved-changes guard when closing a document.

#### Scenario: Discover and choose a view mode
- **WHEN** an assistive client inspects the Compact or Standard view-mode controls
- **THEN** it receives localized names and the active state for the visible controls
- **AND** activating a control selects the same view mode as a pointer click

#### Scenario: Discover and switch document tabs
- **WHEN** an assistive client inspects a window with multiple tabs
- **THEN** it receives the displayed tab names and can identify the selected tab
- **AND** activating a tab or its close control follows the corresponding pointer behavior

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

### Requirement: macOS native file panels own editing shortcuts
While a native file panel has keyboard focus its editing commands SHALL stay with the panel and leave the underlying document untouched.

#### Scenario: Paste into Go to Folder
- **WHEN** the user pastes in Go to Folder during Word import and cancels
- **THEN** the field receives the text and the editor and saved file remain unchanged even with silent autosave enabled

### Requirement: Find feedback belongs to the active document
Search counts shown in the status bar SHALL refer to the active document and search domain.

#### Scenario: Switch to an unmatched document
- **WHEN** Find is open with three matches and the user switches to a document with none
- **THEN** neither the Find panel nor the status bar shows the old count

### Requirement: Temporary immersive writing
The writer SHALL have a visible way to hide auxiliary panels temporarily, exit in one action and restore panel state, selection, focus and viewport. Focus and typewriter modes SHALL remain independently controlled. Escape SHALL yield to active composition, dialogs, transient controls and Find before leaving immersion.

#### Scenario: Resume the original layout
- **WHEN** the writer enters and exits immersion on the same unchanged tab
- **THEN** its original panels, selection, scroll position and focus return without modifying the document or saved layout

#### Scenario: Preserve new work
- **WHEN** the writer edits or switches documents during immersion and exits
- **THEN** the active document retains its current edits and caret without applying a stale selection

#### Scenario: Dismiss inner interactions first
- **WHEN** Find is open in immersion and Escape is pressed
- **THEN** Find closes and immersion remains until a subsequent unconsumed Escape

### Requirement: Keyboard navigation overlay
The editor SHALL provide localized Quick Open with an independent composition-aware input, keyboard selection, visible focus and scrollable results. The `>` prefix SHALL list menu commands with effective key labels and respect action availability. The overlay SHALL preserve underlying edits, selection and focus on cancellation.

#### Scenario: Run an existing command
- **WHEN** the writer filters commands, selects an available command and confirms
- **THEN** Quick Open closes and the corresponding application action runs once

#### Scenario: Composition and cancellation
- **WHEN** the user composes Chinese text, dismisses candidates and cancels navigation
- **THEN** composition has priority over navigation keys and cancellation restores the previous focus without editing the source

### Requirement: Direct navigation from the writing surface
The normal writing chrome SHALL expose a localized Quick Open control. Its full presentation SHALL reflect the effective binding when assigned. It SHALL adapt to constrained widths, leave document tabs usable and hide with the rest of the chrome in immersion. The picker SHALL expose files, commands and headings as pointer actions while preserving keyboard prefixes, focus restoration, query text and composition safety.

#### Scenario: Find a heading from the toolbar
- **WHEN** the writer opens navigation from the toolbar, types a title and chooses heading mode
- **THEN** the title remains in the query and confirmation uses the current outline

#### Scenario: Switch while composing
- **WHEN** a writer has marked text in Quick Open and attempts to change mode
- **THEN** a mode action does not replace the composition or modify the document

### Requirement: Writing surface orientation
The active tab SHALL have a theme-derived marker independent of its title. Normal save feedback SHALL distinguish pending and saved states and retain error feedback. An empty new Visual Edit document SHALL offer navigation and examples near the insertion area without covering or moving the editable first line.

#### Scenario: Start writing immediately
- **WHEN** the writer types the first character in a fresh Visual Edit document
- **THEN** the affordances disappear without adding placeholder text or an undo step

#### Scenario: Unsaved work
- **WHEN** editing leaves pending changes
- **THEN** a localized save-state label remains legible alongside its visual indication

### Requirement: Local keyboard selection of navigation scopes
Quick Open SHALL provide visible keyboard equivalents for choosing files, commands or headings while keeping the active query and text input focus.

#### Scenario: Search in another scope
- **WHEN** the focused picker receives a scope shortcut
- **THEN** it selects the indicated scope with the search term preserved and leaves document content and selection untouched

#### Scenario: Protect composition
- **WHEN** an input method has marked text in Quick Open
- **THEN** scope selection cannot replace the marked text or switch documents

### Requirement: Separate reading and source counts

Status details SHALL distinguish raw Markdown character counts from a prose reading count.

#### Scenario: Mixed Chinese and Latin prose

- **WHEN** the user inspects detailed counts for prose mixed with fences
- **THEN** the reading count treats Chinese characters and Latin words as reading units and excludes fence payloads and Markdown markers
- **AND** the source character count remains available
