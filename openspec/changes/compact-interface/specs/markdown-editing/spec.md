## ADDED Requirements

### Requirement: Format menu supports additional inline commands
The Format menu SHALL expose underline, strikethrough, inline math, superscript, subscript, and Clear Formatting. These actions SHALL use the canonical Markdown source and the existing undoable editing path. New inline wrappers SHALL apply to a single-line selection or insert a selected placeholder at a caret.

#### Scenario: An inline command wraps a selection
- **WHEN** the user selects suitable text in an editable document and invokes an inline formatting command
- **THEN** the corresponding Markdown or supported inline HTML is written to the source in one undoable edit

#### Scenario: Clear Formatting removes inline styling
- **WHEN** the user selects formatted content or places the caret inside an exact styled span and invokes Clear Formatting
- **THEN** the editor removes the supported style markers in one undoable edit
- **AND** preserves text, hyperlinks, formulas, images, block structure, and ambiguous syntax

## MODIFIED Requirements

### Requirement: Source-text editing with formatting actions
The editor SHALL provide a source-text editing surface where the user types raw Markdown, plus a set of formatting actions (bold, italic, inline code, links, images, headings, lists, task lists, blockquotes, fenced code blocks) that wrap or transform the selected text into the corresponding Markdown syntax. Heading actions exposed in the Paragraph menu and via keyboard shortcuts SHALL include every level from H1 through the configured Heading menu depth maximum (default H1–H5, optionally H1–H6).

#### Scenario: Formatting actions wrap the selection
- **WHEN** the user triggers a formatting action (e.g. bold) with a selection
- **THEN** the selected text is wrapped in the corresponding Markdown markers and the document updates

#### Scenario: Common editing operations
- **WHEN** the user performs insert/delete, selection, copy/cut/paste, undo/redo, or select all
- **THEN** the editor applies the operation and reports status feedback (including for empty-clipboard or no-selection cases)

#### Scenario: Heading level switching
- **WHEN** the user switches the heading level of a line via the Paragraph menu
- **THEN** the line's heading markers are updated without crashing

### Requirement: Keyboard shortcut system
The editor SHALL bind common formatting, file, view, and navigation operations to keyboard shortcuts, with platform-appropriate modifier conventions, and SHALL surface the full shortcut list in-app. Every action in the in-window File, Edit, View, Paragraph, Format, Export, and Help menus that has one or more active keyboard bindings SHALL display the current platform's user-facing shortcut combination or combinations beside its localized action label. Menu actions without an active binding MUST NOT display a shortcut marker.

#### Scenario: Shortcuts follow platform conventions
- **WHEN** the editor runs on macOS vs Windows/Linux
- **THEN** shortcuts use the platform-appropriate modifier key convention (Cmd vs Ctrl)

#### Scenario: Full shortcut reference is available in-app
- **WHEN** the user opens the keyboard shortcut reference from the Help menu
- **THEN** the editor displays the complete, localized list of shortcuts

#### Scenario: Menu items display their shortcuts
- **WHEN** a menu item has an associated shortcut
- **THEN** the shortcut is shown alongside the item label

#### Scenario: Bound in-window menu items display platform shortcuts
- **WHEN** the user opens an in-window application menu on Windows/Linux or macOS
- **THEN** every menu item with an active binding shows the corresponding user-facing shortcut combination or combinations beside its localized action label
- **AND** the displayed modifiers follow the current platform conventions

#### Scenario: Unbound in-window menu items omit shortcut markers
- **WHEN** the user opens an in-window application menu containing an action with no active keyboard binding
- **THEN** that action shows its localized label without an empty, placeholder, or inaccurate shortcut marker

#### Scenario: Conditional heading shortcuts match visible menu entries
- **WHEN** the configured Heading menu depth changes between H1–H5 and H1–H6
- **THEN** every visible bound heading item shows its matching platform shortcut
- **AND** no shortcut label is rendered for a heading item that is not present in the Paragraph menu

### Requirement: Format menu heading depth follows preference
The editor SHALL expose heading formatting entries in the Paragraph menu (in-window dropdown and native OS menu) from H1 through the configured maximum level. The default maximum level SHALL be 5 so H4 and H5 are visible without extra setup. When the maximum level is 6, H6 SHALL also appear alongside H1–H5 with the same behavior as existing heading actions.

#### Scenario: Default menus show H1 through H5
- **WHEN** Heading menu depth is H1–H5 (default)
- **THEN** the Paragraph menu lists heading actions for H1, H2, H3, H4, and H5

#### Scenario: Extended menus show H1 through H6
- **WHEN** Heading menu depth is H1–H6
- **THEN** the Paragraph menu lists heading actions for H1, H2, H3, H4, H5, and H6

#### Scenario: Heading actions apply the selected level
- **WHEN** the user triggers a heading action for level N from the Paragraph menu
- **THEN** the editor applies `MarkdownFormat::Heading(N)` to the current selection or line

### Requirement: Structural Format actions have default keyboard shortcuts
The editor SHALL provide platform-appropriate default keyboard shortcuts for the existing Ordered List, Unordered List, Task List, Blockquote, and Code Fence actions. On Windows and Linux the defaults SHALL be `Ctrl+Shift+[`, `Ctrl+Shift+]`, `Ctrl+Shift+X`, `Ctrl+Shift+Q`, and `Ctrl+Shift+K`, respectively; on macOS the same keys SHALL use `Cmd` in place of `Ctrl`. Invoking an action's effective shortcut SHALL perform the same Markdown transformation as invoking that action from the Paragraph menu. Each action SHALL participate in the existing customizable-shortcut behavior and SHALL expose its effective binding both beside its Paragraph-menu label and in the localized Editing section of the in-app shortcut reference.

#### Scenario: Windows and Linux defaults match the reference mapping
- **WHEN** the editor runs on Windows or Linux with no overrides for the five structural Paragraph actions
- **THEN** Ordered List uses `Ctrl+Shift+[`, Unordered List uses `Ctrl+Shift+]`, Task List uses `Ctrl+Shift+X`, Blockquote uses `Ctrl+Shift+Q`, and Code Fence uses `Ctrl+Shift+K`

#### Scenario: macOS defaults use the platform modifier
- **WHEN** the editor runs on macOS with no overrides for the five structural Paragraph actions
- **THEN** the same actions use `Cmd+Shift+[`, `Cmd+Shift+]`, `Cmd+Shift+X`, `Cmd+Shift+Q`, and `Cmd+Shift+K`, respectively

#### Scenario: Shortcut dispatch matches the Format menu action
- **WHEN** the user invokes the effective shortcut for one of the five actions while a document can be formatted
- **THEN** the editor applies the same ordered-list, unordered-list, task-list, blockquote, or fenced-code transformation that the matching Paragraph-menu item applies

#### Scenario: New shortcuts are discoverable and customizable
- **WHEN** the user opens the Paragraph menu or the Editing section of the in-app shortcut reference
- **THEN** all five actions display their effective platform-specific bindings
- **AND** assigning or resetting an override updates dispatch and both displayed locations through the existing shortcut-customization behavior

### Requirement: Empty ATX headings and empty list items stay rendered
The derived Markdown model SHALL retain empty ATX headings (1–6 opening hashes, with or without following spaces and with no visible title text) as heading blocks with byte-exact source ranges, and SHALL retain empty unordered and ordered list items as list-item blocks with byte-exact source ranges. Visual Edit, Read, and Split Preview SHALL present each such block in its heading or list typography and SHALL reserve the same heading- or list-row height when the payload is empty, rather than omitting the row or replacing it with an Unsupported source island. When the Visual Edit caret or a selection endpoint owns an empty heading or empty list row, Visual Edit SHALL reveal the structural prefix (`#`–`######` plus any following spaces, or the list or task marker) through the existing prefix projection, keep heading or list typography, paint a caret in that row, and accept typed text into the canonical source. Visual Edit SHALL NOT wrap that row in source-island chrome (heavy padding, bordered card, monospace poster background). Empty paragraphs that are not headings or lists remain whitespace or gaps. Caret, focus, and prefix reveal SHALL NOT invalidate per-document-version derived Markdown caches.

#### Scenario: Empty ATX heading remains a heading block
- **WHEN** the document contains a line that is only an ATX marker such as `##`, `###`, or `###     ` (hashes plus optional spaces, any level 1–6)
- **THEN** derivation emits a heading block whose source range covers that line
- **AND** the corresponding Visual Edit block is `Heading` with no Unsupported source island
- **AND** Read and Split Preview reserve heading-row height for that line instead of omitting it

#### Scenario: Empty list item remains a list row
- **WHEN** the document contains a line that is only an unordered or ordered list marker such as `- ` or `1. `
- **THEN** derivation emits a list-item block whose source range covers that line
- **AND** the corresponding Visual Edit block is a list item with no Unsupported source island
- **AND** Read and Split Preview reserve list-row height including the list marker

#### Scenario: Focused empty heading reveals its marker
- **WHEN** the Visual Edit caret owns an empty ATX heading row
- **THEN** the structural prefix (`## ` or equivalent) is visible in heading typography
- **AND** the row is not replaced by a whole-block source island
- **AND** typed text inserts into the canonical Markdown source after the prefix

#### Scenario: Focused empty list item reveals its marker
- **WHEN** the Visual Edit caret owns an empty unordered, ordered, or task-list item whose payload text is empty
- **THEN** the list or task marker remains visible in list typography
- **AND** the row is not replaced by a whole-block source island

#### Scenario: Unfocused empty heading keeps placeholder height
- **WHEN** an empty ATX heading is visible in Visual Edit and does not own the caret
- **THEN** the row keeps heading-sized layout height with no source-island border, padding, or monospace poster chrome
- **AND** switching to Read or Split Preview keeps a heading-sized placeholder for that line

#### Scenario: Format or slash heading on an empty line stays visual
- **WHEN** the user turns an empty Visual Edit row into a heading (Paragraph menu, block menu, or slash command), producing source such as `## `
- **THEN** the row renders as an empty heading with revealed prefix while it owns the caret
- **AND** it does not become an Unsupported source island

#### Scenario: Empty-structure presentation does not reparse
- **WHEN** the user moves the caret onto or off an empty heading or empty list row without changing document text
- **THEN** document version, dirty state, undo history, and derived Markdown caches remain unchanged

### Requirement: Multi-document tab model
The editor SHALL hold zero or more open content tabs within a single window (`tabs` plus an `active_tab` index), rather than a single document per window. A Markdown or curated text tab SHALL carry its own isolated document, cursor/selection, scroll position, undo/redo history, IME composition state, layout caches, dirty flag, and autosave/recovery tracking; a read-only image tab SHALL carry only the state required to identify, load, present, scroll, and close that image. Switching tabs SHALL NOT disturb another tab's state. Tabs for filesystem-backed content SHALL be unique by file path within a window: when an open request targets a file that is already open in another tab, the editor SHALL focus that existing tab instead of opening a duplicate tab. In Standard mode a tab bar SHALL be rendered only when more than one tab is open. In Compact mode the tab bar SHALL be part of the shared top row and remain visible with a single tab.

#### Scenario: Opening files creates switchable tabs with isolated state
- **WHEN** the user opens a second supported file via the file tree with the default tab preference or via the Open in New Tab action
- **THEN** a new document or image tab is appended and activated
- **AND** switching back to the first tab restores that tab's exact content-specific state

#### Scenario: Opening an already-open file focuses its existing tab
- **WHEN** the user opens a supported file by path and that same file is already open in a tab
- **THEN** the existing tab is activated
- **AND** no duplicate tab is appended or replaced
- **AND** an existing document tab preserves its text, dirty flag, cursor/selection, undo/redo history, editor scroll position, preview scroll position, and derived Markdown caches
- **AND** an existing image tab preserves its load result and presentation state

#### Scenario: File opening defaults to a new tab
- **WHEN** the user opens a document with Open documents in current tab disabled
- **THEN** a new tab opens or the existing tab for that file receives focus

#### Scenario: File→Open replaces the active tab
- **WHEN** a normal document open targets a file that is not already open and Open documents in current tab is enabled
- **THEN** the active tab is reused if it is clean or read-only, and a new tab is opened if it is dirty
- **AND** explicit new-tab actions keep their existing behavior

#### Scenario: A forwarded selection preserves all requested tabs
- **WHEN** more than one external document is delivered to a running window in a batch
- **THEN** the new documents each open in a separate tab regardless of the replacement preference

#### Scenario: Tab navigation and closing
- **WHEN** the user presses the next/previous tab shortcut (Ctrl+Tab / Ctrl+Shift+Tab) or clicks a tab / its close button
- **THEN** the active tab switches in opening order, or the targeted tab closes; closing the last tab creates a fresh untitled document rather than closing the window

#### Scenario: Closing an unsaved tab prompts for confirmation
- **WHEN** the user closes a document tab whose content has unsaved changes
- **THEN** the editor prompts for confirmation before discarding those changes
- **AND** closing a read-only image tab never presents an unsaved-changes prompt

#### Scenario: Quitting with multiple unsaved tabs
- **WHEN** the user quits or closes the window while two or more document tabs have unsaved changes and any number of image tabs are open
- **THEN** the editor detects the unsaved document tabs and prompts before discarding them
- **AND** image tabs do not contribute to the dirty-tab count

#### Scenario: Autosave targets the tab that was active when scheduled
- **WHEN** an autosave timer fires after the user has switched tabs
- **THEN** the autosave writes the document tab whose generation was captured at schedule time, not whichever tab is now active
- **AND** an image tab never becomes an autosave target

#### Scenario: Single-tab layout is unchanged
- **WHEN** only one content tab is open
- **THEN** no tab bar is rendered and the active document or image surface occupies the normal document-workspace area
