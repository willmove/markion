# markdown-editing

## Purpose

Covers canonical Markdown source editing, parsing and formatting together with the source-backed, WYSIWYG-oriented Visual Edit surface. Edit and Split modes retain complete raw-source access; Visual Edit keeps exactly mapped constructs rendered or directly editable, progressively reveals only necessary syntax, and preserves complete source islands whenever a lossless mutation cannot be proven.

## Requirements

### Requirement: Markdown parsing via CommonMark + GFM
The parser SHALL parse Markdown using `pulldown-cmark` configured for CommonMark conformance plus the GitHub Flavored Markdown extensions in use (tables, task lists, strikethrough, footnotes, superscript/subscript, highlight, autolinks). Parsing SHALL produce structured data consumed by the preview, Visual Edit, outline, stats, and search subsystems. Source-mapped Visual Edit derivation SHALL incrementally reuse independently parseable top-level regions after a localized source edit and SHALL fall back to a full-document parse whenever global Markdown context, region boundaries, or exact source ranges are uncertain. Incremental and fallback output SHALL be semantically and byte-range equivalent to a full parse of the current canonical source.

#### Scenario: Local edit reparses affected safe regions
- **WHEN** a source edit is confined to an independently parseable top-level region
- **THEN** source-mapped derivation reparses that region and bounded boundary context
- **AND** text-identical unaffected regions are reused without reparsing

#### Scenario: Globally scoped syntax uses full fallback
- **WHEN** an edit can affect reference definitions, footnotes, front matter, an unclosed fence, HTML block boundaries, or another cross-region parse dependency
- **THEN** the editor derives the source-mapped model through the full-document parser
- **AND** it does not publish a speculative incremental mapping

#### Scenario: Incremental output equals full parse
- **WHEN** incremental derivation accepts an edit sequence containing insertions, deletions, replacements, UTF-8 text, block splits, or block merges
- **THEN** its block variants, content, ordering, outline, and every source range equal a full parse of the same canonical source after each edit

#### Scenario: Extended inline syntax is recognized
- **WHEN** the document contains `==highlight==`, `^superscript^`, `~subscript~`, task list items, or footnote references
- **THEN** the parser recognizes these constructs and the preview renders them with their respective styles

#### Scenario: Nested Markdown constructs are preserved
- **WHEN** a block construct contains inline or nested constructs (e.g. a list with nested code, a blockquote with a table)
- **THEN** the parser handles the nesting per CommonMark precedence rules

### Requirement: Source-text editing with formatting actions
The editor SHALL provide a source-text editing surface where the user types raw Markdown, plus a set of formatting actions (bold, italic, inline code, links, images, headings, lists, task lists, blockquotes, fenced code blocks) that wrap or transform the selected text into the corresponding Markdown syntax. Heading actions exposed in the Format menu and via keyboard shortcuts SHALL include every level from H1 through the configured Heading menu depth maximum (default H1–H5, optionally H1–H6).

#### Scenario: Formatting actions wrap the selection
- **WHEN** the user triggers a formatting action (e.g. bold) with a selection
- **THEN** the selected text is wrapped in the corresponding Markdown markers and the document updates

#### Scenario: Common editing operations
- **WHEN** the user performs insert/delete, selection, copy/cut/paste, undo/redo, or select all
- **THEN** the editor applies the operation and reports status feedback (including for empty-clipboard or no-selection cases)

#### Scenario: Heading level switching
- **WHEN** the user switches the heading level of a line via the Format menu
- **THEN** the line's heading markers are updated without crashing

### Requirement: Keyboard shortcut system
The editor SHALL bind common formatting, file, view, and navigation operations to keyboard shortcuts, with platform-appropriate modifier conventions, and SHALL surface the full shortcut list in-app. Every action in the in-window File, Edit, View, Format, Export, and Help menus that has one or more active keyboard bindings SHALL display the current platform's user-facing shortcut combination or combinations beside its localized action label. Menu actions without an active binding MUST NOT display a shortcut marker.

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
- **AND** no shortcut label is rendered for a heading item that is not present in the Format menu

### Requirement: Multi-document tab model
The editor SHALL hold zero or more open content tabs within a single window (`tabs` plus an `active_tab` index), rather than a single document per window. A Markdown or curated text tab SHALL carry its own isolated document, cursor/selection, scroll position, undo/redo history, IME composition state, layout caches, dirty flag, and autosave/recovery tracking; a read-only image tab SHALL carry only the state required to identify, load, present, scroll, and close that image. Switching tabs SHALL NOT disturb another tab's state. Tabs for filesystem-backed content SHALL be unique by file path within a window: when an open request targets a file that is already open in another tab, the editor SHALL focus that existing tab instead of opening a duplicate tab. A tab bar SHALL be rendered only when more than one tab is open; with a single tab the active content surface SHALL use the same space as the pre-tab layout.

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

### Requirement: Editor view modes
The editor SHALL provide four mutually exclusive view modes: Edit (also surfaced as "Source"), Visual Edit, Split Preview, and Read. Source mode SHALL show the Markdown source editing surface without the rendered preview pane. Visual Edit mode SHALL show a single WYSIWYG editing surface where Markdown constructs are presented as close to their rendered result as the editor can edit through an exact, lossless source mutation, with constructs that cannot yet be rendered tracked as WYSIWYG coverage gaps under the `WYSIWYG coverage roadmap` requirement. Split Preview mode SHALL show the Markdown source editing surface and rendered preview pane together, preserving the current live-preview workflow. Read mode SHALL show the rendered Markdown preview without the source editing pane and SHALL NOT allow editing through the rendered preview.

#### Scenario: Edit mode shows only source editing
- **WHEN** the active view mode is Edit (also surfaced as "Source")
- **THEN** the source editing surface is visible and accepts normal editing operations
- **AND** the rendered preview pane is not visible

#### Scenario: Visual Edit mode shows one editable visual surface
- **WHEN** the active view mode is Visual Edit
- **THEN** the editor shows a single WYSIWYG editing surface where Markdown constructs render close to their preview appearance while remaining editable
- **AND** constructs that cannot yet be rendered are tracked as WYSIWYG coverage gaps under the `WYSIWYG coverage roadmap` requirement

#### Scenario: Split Preview mode shows both panes
- **WHEN** the active view mode is Split Preview
- **THEN** the source editing surface and rendered preview pane are both visible
- **AND** edits in the source surface continue to update the preview through the existing derived Markdown state

#### Scenario: Read mode shows only rendered Markdown
- **WHEN** the active view mode is Read
- **THEN** the rendered preview pane is visible without a source editing pane
- **AND** editing through the rendered preview is not permitted

#### Scenario: Mode switching preserves document state
- **WHEN** the user switches between Edit, Visual Edit, Split Preview, and Read for an open document
- **THEN** the document text, dirty flag, cursor/selection, undo/redo history, editor scroll position, preview scroll position, and tab identity are preserved
- **AND** derived preview blocks, outline, stats, syntax highlighting, visual edit blocks, and cached text handles continue to follow the existing per-document-version cache rules

### Requirement: View mode switching shortcuts
The editor SHALL provide one platform-appropriate keyboard shortcut that alternates between Source and Split Preview, direct keyboard shortcuts for Visual Edit and Read, and MAY retain an existing shortcut that cycles through all view modes. The Source/Split Preview shortcut SHALL be `Ctrl+/` on Windows and Linux and `Cmd+/` on macOS. When invoked from Visual Edit or Read, it SHALL enter Source first.

#### Scenario: Direct shortcut enters Split Preview mode
- **WHEN** the active view mode is Source and the user presses the Source/Split Preview shortcut
- **THEN** the active view mode becomes Split Preview
- **AND** status feedback identifies Split Preview mode

#### Scenario: Combined shortcut returns to Source from Split Preview
- **WHEN** the active view mode is Split Preview and the user presses the Source/Split Preview shortcut
- **THEN** the active view mode becomes Source
- **AND** status feedback identifies Source mode

#### Scenario: Direct shortcut enters Edit mode
- **WHEN** the active view mode is Visual Edit or Read and the user presses the Source/Split Preview shortcut
- **THEN** the active view mode becomes Source
- **AND** a subsequent invocation enters Split Preview

#### Scenario: Direct shortcut enters Visual Edit mode
- **WHEN** the user presses the Visual Edit mode shortcut
- **THEN** the active view mode becomes Visual Edit
- **AND** status feedback identifies Visual Edit mode

#### Scenario: Direct shortcut enters Read mode
- **WHEN** the user presses the Read mode shortcut
- **THEN** the active view mode becomes Read
- **AND** status feedback identifies Read mode

#### Scenario: Mode shortcuts follow platform conventions
- **WHEN** the editor runs on macOS versus Windows/Linux
- **THEN** the view mode shortcuts use the same `secondary` modifier convention as other application shortcuts

#### Scenario: Source layout toggle preserves document state and caches
- **WHEN** the user alternates between Source and Split Preview with the combined shortcut
- **THEN** document text, dirty state, cursor and selection, undo and redo history, scroll positions, and tab identity remain unchanged
- **AND** derived Markdown state continues to follow the existing per-document-version cache rules

### Requirement: Source-backed Visual Edit mode
The editor SHALL provide a Visual Edit mode whose default presentation contract is WYSIWYG (what you see is what you get): every Markdown construct SHALL be presented as close to its rendered result as the editor can edit through an exact, lossless source mutation. `MarkdownDocument.text` SHALL remain the single canonical editable representation — Visual Edit is a presentation and editing contract over that text, not a parallel rendered document model. Every Visual Edit mutation SHALL flow through the existing source-mutation path (dirty-state, undo/redo, autosave, recovery, per-tab isolation), and SHALL NOT edit an inferred rendered tree. Constructs that the editor currently cannot present in rendered form are classified as **WYSIWYG coverage gaps** under the `WYSIWYG coverage roadmap` requirement, not as accepted end states; each gap SHALL show raw source only as a transitional measure until a future change closes it. While Keep inline syntax hidden is off, math SHALL be rendered while unfocused and SHALL reveal its complete authored delimiter group when focused. While Keep inline syntax hidden is on, inline math SHALL stay rendered in the line and its payload SHALL be edited only through the off-flow editor in `Stable visual inline editing`; display and fenced math SHALL keep the payload editor beside the rendered formula. Math SHALL NOT be mutated through an inferred rendered formula tree.

#### Scenario: Visual prose editing updates Markdown source
- **WHEN** the user edits visible prose inside a paragraph, heading, blockquote, or list item in Visual Edit mode
- **THEN** the corresponding Markdown source text is updated
- **AND** the document dirty flag and undo history are updated through the existing document mutation path

#### Scenario: Visual formatting actions remain source-backed
- **WHEN** the user applies bold, italic, inline code, link, image, heading, list, task list, blockquote, or fenced-code formatting in Visual Edit mode
- **THEN** the editor updates the underlying Markdown markers in `MarkdownDocument.text`
- **AND** switching to Source mode shows Markdown source that represents the visual result

#### Scenario: Focused syntax can be exposed for editing
- **WHEN** Keep inline syntax hidden is off and the cursor enters visually formatted inline content whose hidden Markdown syntax is needed for precise editing
- **THEN** the editor SHALL reveal the smallest complete source syntax group for that focused content (progressive-reveal WYSIWYG)
- **AND** the construct SHALL NOT be mutated through an ambiguous rendered-tree edit

#### Scenario: Unfocused math is rendered in Visual Edit
- **WHEN** valid inline, display, or fenced math is visible in Visual Edit and neither its source range nor delimiter group is focused
- **THEN** inline math appears as a baseline-aligned formula atom and display math appears as a typeset block
- **AND** the authored Markdown remains the canonical content

#### Scenario: Focused inline math reveals one complete source group
- **WHEN** Keep inline syntax hidden is off and the caret or a selection endpoint enters an inline math source range in Visual Edit
- **THEN** the complete byte-exact delimiter group is revealed as one editable source range
- **AND** unrelated prose in the same block remains rendered

#### Scenario: Focused display math uses a source edit island
- **WHEN** the user focuses `$$...$$` or fenced `math` content in Visual Edit
- **THEN** that formula presents an editable payload containing its exact authored syntax alongside the rendered formula
- **AND** moving focus away restores formula rendering without changing the document version

#### Scenario: Complex constructs use conservative edit islands
- **WHEN** the user focuses a construct that the `WYSIWYG coverage roadmap` classifies as an open gap (for example a front-matter region, an indented code block, an unclosed code fence, or a paragraph containing decoded HTML entities)
- **THEN** the editor SHALL show the authored source as a transitional editing affordance and SHALL classify the construct against the roadmap
- **AND** the construct SHALL NOT be mutated through an ambiguous rendered-tree edit
- **AND** the gap SHALL be tracked for closure by a future change that moves the construct into rendered or progressive-reveal WYSIWYG

#### Scenario: Visual-only interaction does not reparse unnecessarily
- **WHEN** the user moves the cursor, changes selection, hovers text, or focuses a rendered editor or transitional source view without changing document text
- **THEN** the document version SHALL remain unchanged
- **AND** derived Markdown caches SHALL NOT be invalidated

### Requirement: Visual Edit caret placement preserves the viewport
When Visual Edit is active, moving the source caret SHALL change the virtualized list scroll offset only when the caret would otherwise sit outside the current viewport plus a small inset margin. A pointer click or in-viewport drag that hit-tests an already painted Visual Edit row, and whose resulting caret remains inside that inset, SHALL leave `visual_list` scroll state unchanged so the caret appears at the click location without moving the rendered text. Keyboard navigation, search navigation, mode entry, and caret-moving edits SHALL still reveal an off-screen caret, but they SHALL use the same geometry test: if the target caret or its owning painted row is already inside the inset, they SHALL NOT pin that row to the viewport top or otherwise jump the document. Pinning a later list item to the top is reserved for rows that have no usable caret or item geometry and that sit below the previously measured window; a row that was in the prior visible range and is only temporarily unmeasured because it was spliced SHALL NOT be pinned. When item bounds are missing, the geometry test SHALL use the last painted caret rectangle for that tab if it is still a positive-height rect. Pixel-follow after paint SHALL apply only the minimum delta needed to bring a clipped caret into the inset. Caret geometry, reveal flags, and scroll adjustments SHALL remain per-tab interaction state and SHALL NOT increment `MarkdownDocument.version()` or invalidate derived Markdown caches.

#### Scenario: Clicking a visible mid-document row does not scroll
- **WHEN** the user clicks painted Visual Edit text that is already fully inside the viewport and is not the last content line sitting on the clip
- **THEN** the source caret moves to the clicked source offset
- **AND** the Visual Edit list `logical_scroll_top` is unchanged
- **AND** the painted caret remains at the click location

#### Scenario: Clicking a visible lower row does not pin it to the top
- **WHEN** the Visual Edit viewport is scrolled so several rows are visible
- **AND** the user clicks a later painted row that is still fully inside the viewport inset
- **THEN** that row is not scrolled to the viewport top
- **AND** already-visible rendered text does not jump

#### Scenario: In-viewport drag selection does not jump the document
- **WHEN** the user drag-selects Visual Edit text that stays inside the viewport inset
- **THEN** the source selection updates
- **AND** the Visual Edit list scroll offset is unchanged

#### Scenario: Last-line click stays put when the caret remains in view
- **WHEN** the last rendered content line is already fully inside the viewport inset
- **AND** the user clicks that line
- **THEN** the caret is placed at the click location
- **AND** the viewport does not jump

#### Scenario: Off-screen keyboard or search navigation still reveals the caret
- **WHEN** keyboard navigation, search navigation, or mode entry moves the source caret to a visual row outside the current viewport inset
- **THEN** the Visual Edit list scrolls the minimum amount needed to bring that caret into the inset
- **AND** a later manual wheel or scrollbar movement is not forced back to the caret unless another off-inset caret move occurs

#### Scenario: Last-line typing that would clip follows by a minimum delta
- **WHEN** a caret-moving edit at the document tail would place the painted caret below the viewport inset
- **THEN** the list scrolls just enough to keep the caret inside the inset
- **AND** it does not pin the tail row to the viewport top if that row is already measured or was already in the visible range

#### Scenario: Unmeasured tail rows can still be pinned to become measurable
- **WHEN** a caret-moving edit creates or targets a Visual Edit row that has no usable caret or item geometry and sits below the previously measured window
- **THEN** the list may pin that item so it can be laid out
- **AND** a subsequent pixel-follow keeps the painted caret inside the inset

#### Scenario: Pointer placement does not reparse
- **WHEN** the user clicks or drag-selects in Visual Edit without changing document text
- **THEN** the document version, dirty flag, undo history, and derived Markdown caches remain unchanged

#### Scenario: Remeasuring a visible table does not pin it to the top
- **WHEN** a cell edit or its Undo remeasures a source-owned table that was fully inside the viewport inset
- **THEN** the pre-layout reveal does not pin that table to the viewport top
- **AND** post-paint caret follow applies only the minimum overflow delta if the new content needs it

#### Scenario: Typing in a visible mid-document row does not scroll
- **WHEN** the Visual Edit viewport is scrolled so several rows are visible
- **AND** the source caret is in a later painted row that is fully inside the viewport inset
- **AND** the user types or replaces text in that row without moving the caret outside the inset
- **THEN** the Visual Edit list `logical_scroll_top` is unchanged
- **AND** that row is not pinned to the viewport top

#### Scenario: IME replacement in a visible row does not pin
- **WHEN** an IME composition or other in-viewport source replacement updates the document while the caret remains inside the viewport inset
- **THEN** the Visual Edit list does not pin the owning row to the viewport top
- **AND** `logical_scroll_top` is unchanged except for the minimum pixel-follow if the painted caret would clip

#### Scenario: In-viewport Enter does not pin a still-visible successor
- **WHEN** the user presses Enter in Visual Edit and the resulting caret remains inside the viewport inset
- **THEN** the list does not pin the new or split row to the viewport top solely because it was spliced and briefly unmeasured
- **AND** already-visible rendered text above the caret does not jump away

#### Scenario: Pointer interactions within an oversized visual item
- **WHEN** the user clicks or drag-selects rendered text in a code block or wrapped paragraph that is taller than the viewport
- **AND** the clicked caret row or both selection endpoints are inside the viewport inset
- **THEN** the source caret or selection follows the pointer while the viewport stays fixed from press through release
- **AND** this behavior applies with typewriter mode enabled or disabled

### Requirement: Pane scroll state with visible scrollbars
The editor SHALL preserve each tab's source editor, Visual Edit, and rendered preview scroll positions while exposing visible scrollbar controls for those surfaces. Using a scrollbar, mouse wheel, or trackpad SHALL update the same per-tab scroll state for the visible surface without modifying document text or derived Markdown state. Visual Edit SHALL keep its own per-tab virtualized-list scroll state, independent of the rendered preview list, even though both may represent the same document. Visual Edit SHALL include a trailing document-end padding band in its scrollable extent, sized from the current Visual Edit viewport (about half the viewport height), so the last rendered content line can be scrolled away from the pane clip and last-line pointer placement does not have to jump already-visible text. That padding is presentation-only: it SHALL NOT appear in `MarkdownDocument.text`, in cached `VisualBlock` slices, or in other derived Markdown state. When the persisted Sync scroll preference is enabled and the active view mode is Split Preview, scrolling either pane SHALL additionally update the other pane's per-tab scroll position so both viewport anchors represent the same source-backed document location, using rendered preview blocks' source ranges and within-block progress instead of matching whole-document scroll fractions. This coupling SHALL NOT merge the two panes' scroll states into a shared scroll: each pane SHALL retain its own scroll handle or list state, driver/follower observations SHALL remain isolated per tab, and a programmatic follower update SHALL NOT be mistaken for new user input. Synchronization SHALL NOT reset the preview list, reparse the document, mutate document text, or invalidate derived Markdown caches. When Sync scroll is disabled, when the active view mode is not Split Preview, or when no current source mapping is available, the two panes SHALL not be coupled. Scrolling Visual Edit, including by dragging its scrollbar, SHALL NOT establish a Split Preview sync-scroll driver.

#### Scenario: Editor scrollbar preserves tab scroll state
- **WHEN** the user scrolls the source editor pane by dragging its scrollbar and then switches away from and back to the tab
- **THEN** the source editor pane returns to the same scroll position

#### Scenario: Preview scrollbar preserves tab scroll state
- **WHEN** the user scrolls the rendered preview pane by dragging its scrollbar and then switches away from and back to the tab
- **THEN** the rendered preview pane returns to the same scroll position

#### Scenario: Visual Edit scrollbar preserves tab scroll state
- **WHEN** the user scrolls the Visual Edit surface by dragging its scrollbar and then switches away from and back to the tab
- **THEN** the Visual Edit surface returns to the same scroll position
- **AND** the rendered preview scroll position for that tab is unchanged

#### Scenario: Scrollbar navigation does not mutate document state
- **WHEN** the user drags the editor, Visual Edit, or preview scrollbar
- **THEN** the document text, dirty flag, undo/redo history, preview blocks, outline, stats, syntax highlighting cache, and cached text handle remain governed by the existing document-version rules

#### Scenario: Visual Edit scrollbar does not drive Sync scroll
- **WHEN** Sync scroll is enabled
- **AND** the user drags the Visual Edit scrollbar or otherwise scrolls Visual Edit
- **THEN** no Split Preview follower pane is moved
- **AND** later entering Split Preview does not treat that Visual Edit scroll as a preview-driven sync update

#### Scenario: Sync scroll couples panes by document location without merging state
- **WHEN** Sync scroll is enabled and the active view mode is Split Preview
- **AND** the user scrolls one of the two panes
- **THEN** the other pane moves to the source-backed document location represented by the driving pane's viewport anchor
- **AND** each pane still holds its own scroll handle or list state, and switching tabs still restores each tab's independent scroll positions
- **AND** no preview list reset, document mutation, cache invalidation, or Markdown reparse occurs

#### Scenario: Local height differences do not select an unrelated block
- **WHEN** the source and rendered representations have non-uniform local height ratios
- **AND** Sync scroll follows a scroll across those regions
- **THEN** the follower remains aligned to the driving pane's source-backed block and relative position rather than to the same fraction of its total scrollable range

#### Scenario: Programmatic follower movement does not reverse the driver
- **WHEN** Sync scroll writes a mapped target to the follower pane
- **THEN** the next reconciliation treats that movement as the expected follower result
- **AND** it does not move the original driving pane back toward the follower's previous position

#### Scenario: Independent scroll resumes when Sync scroll is disabled
- **WHEN** Sync scroll is disabled or the view mode is not Split Preview
- **THEN** scrolling one pane does not move the other pane

#### Scenario: Visual Edit end padding lets the last line leave the clip
- **WHEN** a Visual Edit document has at least one rendered content row and the pane is taller than that row
- **THEN** the scrollable extent includes a trailing padding band of about half the current Visual Edit viewport
- **AND** the user can scroll until the last rendered content line sits away from the pane bottom clip

#### Scenario: Visual Edit end padding does not enter the document
- **WHEN** the Visual Edit list shows its document-end padding band
- **THEN** `MarkdownDocument.text`, the cached visual-block slice, dirty state, and derived Markdown caches are unchanged by the presence of that padding

#### Scenario: Clicking the end padding places the caret at the document end
- **WHEN** the user clicks the Visual Edit document-end padding band
- **THEN** the source caret moves to the document end
- **AND** the list does not pin a content row to the viewport top unless the resulting caret would sit outside the viewport inset

### Requirement: Preview pane free-range text selection and copy
When the rendered preview pane is visible (Split Preview or Read mode), the editor SHALL allow the user to select textual content with the pointer across one or more contiguous preview blocks in document order (for example a heading together with following paragraphs, or multiple list items) and copy the selected plain text to the system clipboard via Copy (menu or shortcut). Selection and copy in the preview SHALL NOT mutate the document text, dirty flag, undo/redo history, or derived Markdown caches. The preview SHALL remain non-editable: cut, paste, and typing MUST NOT apply to preview content. A non-empty preview selection SHALL take copy precedence over the source editor selection.

#### Scenario: Drag-select across multiple preview blocks
- **WHEN** the rendered preview pane is visible and the user drag-selects from text in one preview block into text in a later or earlier block in document order
- **THEN** the selection covers the contiguous textual content between the drag start and end (partial first and last runs, full runs in between)
- **AND** the selection is highlighted across those runs
- **AND** the document text and derived Markdown state are unchanged

#### Scenario: Drag-select within a single preview text run
- **WHEN** the rendered preview pane is visible and the user drag-selects text within a single preview text run
- **THEN** the selected range is highlighted in that run
- **AND** the document text and derived Markdown state are unchanged

#### Scenario: Copy free-range selection as plain text
- **WHEN** a non-empty multi-block or single-run preview selection exists and the user invokes Copy (menu or shortcut)
- **THEN** the selected plain text (joined across covered runs in document order) is written to the system clipboard
- **AND** the document text, dirty flag, and undo/redo history are unchanged

#### Scenario: Preview selection takes copy precedence
- **WHEN** a non-empty preview text selection exists and the source editor also has a selection
- **THEN** Copy uses the preview selection's plain text rather than the source editor selection

#### Scenario: Read mode allows free-range copy but not edit
- **WHEN** the active view mode is Read and the user selects preview text spanning multiple blocks and copies it
- **THEN** the clipboard receives the selected plain text
- **AND** interacting with the preview still does not mutate the document text

#### Scenario: Link click still works alongside free-range selection
- **WHEN** the user clicks a preview link without creating a meaningful text selection
- **THEN** the link opens as before
- **AND** a drag that creates a non-empty selection does not open the link

### Requirement: Preview pane context menu with multi-format copy
When the rendered preview pane is visible, the editor SHALL provide a right-click context menu on the preview with actions to copy the current preview selection as plain text, as Markdown source, and as an HTML fragment. The menu SHALL also offer Select All for preview textual content, and Copy Link Address when the right-click resolves to a link URL. Context-menu actions SHALL NOT mutate the document text, dirty flag, undo/redo history, or derived Markdown caches.

#### Scenario: Right-click opens the preview context menu
- **WHEN** the preview pane is visible and the user right-clicks inside it
- **THEN** a context menu appears at the pointer with the localized copy and selection actions

#### Scenario: Copy as Markdown from a multi-block selection
- **WHEN** a non-empty preview selection covering one or more blocks exists and the user chooses Copy as Markdown
- **THEN** the clipboard receives Markdown source corresponding to the selected region (derived from document source ranges for the covered blocks)
- **AND** the document remains unmodified

#### Scenario: Copy as HTML from a preview selection
- **WHEN** a non-empty preview selection exists and the user chooses Copy as HTML
- **THEN** the clipboard receives an HTML fragment for that selection
- **AND** the document remains unmodified

#### Scenario: Copy as Plain Text from the context menu
- **WHEN** a non-empty preview selection exists and the user chooses Copy as Plain Text
- **THEN** the clipboard receives the same plain text that Edit→Copy would produce for that selection

#### Scenario: Copy actions disabled without a selection
- **WHEN** the preview context menu is open and there is no non-empty preview selection
- **THEN** Copy as Plain Text, Copy as Markdown, and Copy as HTML are unavailable (disabled or omitted)
- **AND** Select All remains available

#### Scenario: Select All selects the full preview text
- **WHEN** the user chooses Select All from the preview context menu
- **THEN** the preview selection covers all textual preview content for the active document from the first run to the last

#### Scenario: Copy Link Address when right-clicking a link
- **WHEN** the user right-clicks a preview link and chooses Copy Link Address
- **THEN** the clipboard receives that link's URL
- **AND** the document remains unmodified

### Requirement: Preview pane text selection and copy
When the rendered preview pane is visible (Split Preview or Read mode), the editor SHALL allow the user to select textual content in the preview with the pointer and copy the selected plain text to the system clipboard. Selection and copy in the preview SHALL NOT mutate the document text, dirty flag, undo/redo history, or derived Markdown caches. The preview SHALL remain non-editable: cut, paste, and typing MUST NOT apply to preview content.

#### Scenario: Drag-select preview text
- **WHEN** the rendered preview pane is visible and the user drag-selects text within a preview text run (heading, paragraph, list item body, blockquote, code block body, table cell, or other textual preview content)
- **THEN** the selected range is highlighted in the preview
- **AND** the document text and derived Markdown state are unchanged

#### Scenario: Copy selected preview text
- **WHEN** a non-empty preview text selection exists and the user invokes Copy (menu or shortcut)
- **THEN** the selected plain text is written to the system clipboard
- **AND** the document text, dirty flag, and undo/redo history are unchanged

#### Scenario: Preview selection takes copy precedence
- **WHEN** a non-empty preview text selection exists and the source editor also has a selection
- **THEN** Copy uses the preview selection's plain text rather than the source editor selection

#### Scenario: Read mode allows copy but not edit
- **WHEN** the active view mode is Read and the user selects preview text and copies it
- **THEN** the clipboard receives the selected plain text
- **AND** interacting with the preview still does not mutate the document text

#### Scenario: Link click still works alongside selection
- **WHEN** the user clicks a preview link without creating a meaningful text selection
- **THEN** the link opens as before
- **AND** a drag that creates a non-empty selection does not open the link

### Requirement: Format menu heading depth follows preference
The editor SHALL expose heading formatting entries in the Format menu (in-window dropdown and native OS menu) from H1 through the configured maximum level. The default maximum level SHALL be 5 so H4 and H5 are visible without extra setup. When the maximum level is 6, H6 SHALL also appear alongside H1–H5 with the same behavior as existing heading actions.

#### Scenario: Default menus show H1 through H5
- **WHEN** Heading menu depth is H1–H5 (default)
- **THEN** the Format menu lists heading actions for H1, H2, H3, H4, and H5

#### Scenario: Extended menus show H1 through H6
- **WHEN** Heading menu depth is H1–H6
- **THEN** the Format menu lists heading actions for H1, H2, H3, H4, H5, and H6

#### Scenario: Heading actions apply the selected level
- **WHEN** the user triggers a heading action for level N from the Format menu
- **THEN** the editor applies `MarkdownFormat::Heading(N)` to the current selection or line

### Requirement: Heading keyboard shortcuts respect configured depth
The editor SHALL bind `Ctrl+4` and `Ctrl+5` (platform `secondary-4/5`) to Heading 4 and 5 by default, in addition to the existing H1–H3 shortcuts. When Heading menu depth is H1–H6, the editor SHALL also bind `Ctrl+6` to Heading 6. The keyboard shortcut reference SHALL list H4 and H5 by default and H6 only when Heading menu depth is H1–H6.

#### Scenario: Default shortcuts apply H4 and H5
- **WHEN** Heading menu depth is H1–H5 and the user presses the Heading 4 shortcut
- **THEN** the editor applies a level-4 heading to the current selection or line

#### Scenario: Shortcut reference documents extended headings conditionally
- **WHEN** the user opens the keyboard shortcut reference and Heading menu depth is H1–H6
- **THEN** the reference includes Heading 4, 5, and 6 shortcuts

### Requirement: Visual Edit inline formatting fidelity
Visual Edit SHALL render byte-exact supported inline formatting in prose blocks without exposing its Markdown delimiters while the construct is unfocused. Supported formatting SHALL include emphasis, strong emphasis, safely nested strong/emphasis combinations, strikethrough, inline code, links, highlight, superscript, subscript, backslash-escaped ASCII punctuation, decoded HTML entity references that reconstruct against the parser, angle-bracket autolinks, and exactly recognized inline HTML in the supported subset. A backslash followed by an ASCII punctuation character SHALL render as the literal punctuation character with the backslash hidden as a marker. A decoded HTML entity reference SHALL render as its decoded character(s) with the authored `&…;` token hidden as a marker, and each decoding SHALL match the semantic parser's decoding byte-for-byte. The supported inline-HTML subset SHALL consist of the style pairs `<em>`/`<i>`, `<strong>`/`<b>`, `<s>`/`<del>`/`<strike>`, `<code>`, `<mark>`, `<sub>`, and `<sup>`, plus the void line-break forms `<br>`, `<br/>`, and `<br />`, including when those tags carry only ignorable attributes `class`, `id`, or `clear`; their tags SHALL be hidden markers whose styling composes with Markdown formatting, and `<br>` SHALL render as an authored line break inside the inline flow. Supported links SHALL include reference-style links (full `[text][label]`, collapsed `[label][]`, and shortcut `[label]` forms) whose definitions appear elsewhere in the document, and pulldown-recognized angle-bracket autolinks: Visual Edit SHALL resolve reference-style links against the document's link reference definitions, while definitions inside fenced code blocks SHALL NOT create links. Resolving document-scoped definitions SHALL preserve exact in-block source ranges — rendering and reveal mappings for the block's own content remain byte-identical to a full-document parse. Moving the caret or a selection endpoint into a supported formatted construct — including an escaped-character group, an entity token, an autolink, or a supported inline-HTML element — SHALL reveal one safe containing source group for precise editing without converting unrelated inline content in the same block to raw Markdown. Unknown, stray, or unpaired inline HTML SHALL present as inert source atoms in the mixed layout. Constructs whose source/display mapping is malformed, crossing, or otherwise ambiguous — including backslash sequences outside the proven subset and entity references that cannot be reconstructed — SHALL show conservative source runs for the affected slice and SHALL NOT guess a rendered-tree mutation.

#### Scenario: Default inline formatting paragraph stays visual
- **WHEN** the default welcome document is opened in Visual Edit mode and its Inline formatting paragraph is not focused
- **THEN** supported Markdown delimiters in that paragraph are hidden
- **AND** italic, bold, combined bold-and-italic, strikethrough, inline code, link, highlight, superscript, and subscript content is rendered with its corresponding visual style

#### Scenario: Reference-style link resolves against a document-level definition
- **WHEN** a prose block contains a reference-style link whose definition line appears in a different block of the same document
- **THEN** Visual Edit renders the link label with link styling and hides the reference brackets while unfocused, exactly as Split Preview and Read modes do
- **AND** moving the caret into the link reveals the complete local `[text][label]` source group for editing
- **AND** all in-block source ranges (runs, reveal groups, markers) are identical to those of a full-document parse

#### Scenario: Reference-style link forms all resolve
- **WHEN** a document defines a link reference and uses it via the full `[text][label]`, collapsed `[label][]`, or shortcut `[label]` form in Visual Edit
- **THEN** each form renders as a link rather than literal bracketed text

#### Scenario: Bracketed text inside fenced code does not become a link
- **WHEN** a fenced code block contains a line shaped like a link reference definition
- **THEN** that line does not register as a definition
- **AND** matching `[text][label]` prose elsewhere in the document remains literal text in Visual Edit

#### Scenario: Undefined reference remains literal
- **WHEN** a prose block contains `[text][label]` with no matching definition anywhere in the document
- **THEN** Visual Edit renders it as literal text, matching CommonMark behavior

#### Scenario: Nested formatting reveals one safe containing group
- **WHEN** the caret or a selection endpoint enters byte-exact nested strong/emphasis content in Visual Edit
- **THEN** the editor reveals one outermost containing Markdown source range without duplicating text
- **AND** source/display mappings remain monotonic and UTF-8 safe
- **AND** unrelated inline content in the same block remains rendered

#### Scenario: Extended inline markers remain source-backed
- **WHEN** the caret enters a valid highlight, superscript, or subscript construct in Visual Edit
- **THEN** the complete local delimiters are revealed for editing
- **AND** moving the caret away hides those delimiters and restores the visual style
- **AND** cursor-only reveal does not change the document version or invalidate cached visual blocks

#### Scenario: Escaped punctuation renders as literal text
- **WHEN** an unfocused prose block contains backslash-escaped ASCII punctuation such as `\*` or `\.`
- **THEN** the paragraph renders as normal prose showing the literal punctuation character, not a whole-block source island
- **AND** the backslash stays hidden while the rest of the paragraph remains rendered
- **AND** the rendering matches Split Preview and Read mode visible text

#### Scenario: Escaped construct reveals its authored group
- **WHEN** the caret or a selection endpoint moves into an escaped-character group such as `\*` (including the escaped-backslash form `\\`)
- **THEN** the complete authored backslash-plus-character source group is revealed for editing
- **AND** moving the caret away hides the backslash again and restores the literal rendering without changing the document version

#### Scenario: Escapes compose with Markdown formatting
- **WHEN** a prose block contains an escape inside other supported formatting, such as `**a \* b**`
- **THEN** the escaped character renders literally inside the styled construct with the backslash hidden
- **AND** entering the construct reveals one safe containing source group

#### Scenario: Inline HTML style pair renders with hidden tags
- **WHEN** an unfocused prose block contains an exact unattributed pair such as `text <em>em</em> more` or `a <strong>b</strong> c`
- **THEN** the paragraph renders as normal prose with the tagged content carrying the corresponding visual style
- **AND** the tags stay hidden and the block does not collapse into an HTML source island

#### Scenario: Inline HTML element reveals its complete source
- **WHEN** the caret or a selection endpoint moves into content between a supported inline-HTML tag pair
- **THEN** the complete element source — opening tag, content, and closing tag — is revealed as one group for editing
- **AND** moving the caret away hides the tags and restores the rendered form without changing the document version

#### Scenario: Inline `<br>` renders an authored line break
- **WHEN** an unfocused prose block contains a void `<br>`, `<br/>`, or `<br />` form
- **THEN** the paragraph renders the same stacked line-break layout it uses for authored hard breaks, without collapsing into an HTML source island
- **AND** caret activation of the tag reveals its authored source with pointer and keyboard resolution limited to the tag's safe source boundaries

#### Scenario: Unsupported inline HTML remains conservative
- **WHEN** a prose block contains inline HTML outside the supported subset — an unknown tag, a tag carrying non-ignorable attributes, or an unpaired or crossing tag pair
- **THEN** Visual Edit shows those tags as byte-exact inert source fragments in the mixed layout
- **AND** the editor does not guess a rendered-tree mutation for that content
- **AND** the paragraph is not replaced by a whole-block source island
- **AND** inline `<img>` tags keep their existing image-atom rendering and mixed-path behavior

#### Scenario: Angle-bracket autolinks render as progressive-reveal links
- **WHEN** a prose block contains an angle-bracket autolink such as `<https://example.com>` or `<user@example.com>`
- **THEN** Visual Edit renders the autolink as a progressive-reveal link
- **AND** moving the caret into the construct reveals the complete authored `<…>` group

#### Scenario: Ambiguous inline syntax remains conservative
- **WHEN** a prose block contains malformed, crossing, or byte-inexact inline syntax whose visible text cannot be reconstructed byte-exactly from the authored slice
- **THEN** Visual Edit preserves a source-backed transitional editing affordance for the affected slice
- **AND** the editor does not guess a rendered-tree mutation for that construct

#### Scenario: Decoded entity renders as literal text
- **WHEN** an unfocused prose block contains an HTML entity reference in the proven set, such as `&amp;`, `&#39;`, or `&#x2014;`
- **THEN** the paragraph renders as normal prose showing the decoded character, not a whole-block source island
- **AND** the `&…;` token stays hidden while the rest of the paragraph remains rendered
- **AND** the rendering matches Split Preview and Read mode visible text

#### Scenario: Decoded entity reveals its authored token
- **WHEN** the caret or a selection endpoint moves into a decoded entity run such as `&amp;` or `&#39;`
- **THEN** the complete authored `&…;` token is revealed as one editable source group
- **AND** moving the caret away hides the token again and restores the decoded rendering without changing the document version

#### Scenario: Entities compose with Markdown formatting and escapes
- **WHEN** a prose block mixes an entity with other supported decoded syntax, such as `**a &amp; \* b**`
- **THEN** the decoded character and the escaped character render literally inside the styled construct with the `&…;` and `\` bytes hidden
- **AND** entering the construct reveals one safe containing source group

#### Scenario: Angle-bracket autolinks are a tracked WYSIWYG gap
- **WHEN** a prose block contains an angle-bracket autolink such as `<https://example.com>` or `<user@example.com>`
- **THEN** the autolink is no longer a WYSIWYG coverage gap: it renders as a progressive-reveal link (see "Angle-bracket autolinks render as progressive-reveal links")
- **AND** it is absent from the `WYSIWYG coverage roadmap` open-gap list

#### Scenario: Unproven entity forms remain conservative
- **WHEN** a prose block contains an entity reference outside the proven decode table — a multi-codepoint entity such as `&NotEqualTilde;`, a named entity absent from the maintained table, or an invalid reference
- **THEN** Visual Edit preserves the source-backed transitional editing affordance for that block and classifies the construct as a WYSIWYG coverage gap under the roadmap
- **AND** the editor does not guess a decoded rendering or a rendered-tree mutation for that construct

### Requirement: Visual Edit whitespace activation
The system SHALL keep source-backed whitespace ranges available for exact caret mapping. In Visual Edit, a `Whitespace` row SHALL remain that source range's hit target and SHALL NOT be wrapped in a source-island box (border, monospace styling, or differentiated background). Source islands SHALL remain reserved for blocks whose source has no rendered visual form or for inline runs whose source/display mapping is ambiguous.

A whitespace row that lies strictly between two other blocks and contains at least one newline SHALL treat its first newline as the structural block separator: that separator occupies the rendered paragraph spacing and MUST NOT add a body-height blank line. Each further newline in the same row SHALL occupy one body paragraph line, capped at the existing pathological bound. A leading whitespace row, and a whitespace row that reaches the document end, SHALL occupy one body paragraph line per newline in the row and SHALL NOT add a further phantom line for the caret sitting at the document end. An empty document-end insertion row (the row that exists so the caret can sit after a block that already consumed its own line ending) SHALL NOT occupy a body-height blank line.

The row SHALL present an I-beam pointer and accept pointer placement onto an existing offset inside its source range, including a structural separator whose only extent is paragraph spacing. Clicking a whitespace row SHALL move the caret into that range and MUST NOT insert a newline or otherwise mutate the document text, version, dirty state, undo history, or derived Markdown caches. When the source caret owns a whitespace row, Visual Edit SHALL paint a thin insertion caret in that row and SHALL accept subsequent typed text at the exact source caret position. Typing into a structural separator SHALL insert at that existing newline; following content MAY move down by the height of the new line. Landing offsets SHALL lie inside the whitespace source range. For a single-newline gap between two rendered blocks, the caret SHALL land at `Whitespace.source_range.start` (the authored separator newline), not the first content byte of the following block.

#### Scenario: Clicking a blank line between headings places the caret without mutation
- **WHEN** the Visual Edit caret belongs to a rendered heading and the user clicks the blank-line `Whitespace` row between that heading and another heading
- **THEN** the caret moves onto an existing offset inside that whitespace range (`source_range.start` for a single-newline gap)
- **AND** the document text, version, dirty state, undo history, and derived Markdown cache identity remain unchanged
- **AND** the gap row presents an insertion caret

#### Scenario: Clicking a blank line between a heading and a paragraph places the caret without mutation
- **WHEN** the Visual Edit caret belongs to a rendered block and the user clicks the blank-line `Whitespace` row between a heading and a paragraph
- **THEN** the caret moves onto an existing offset inside that whitespace range
- **AND** the document text, version, dirty state, undo history, and derived Markdown cache identity remain unchanged
- **AND** the gap row becomes the caret-owning typing surface

#### Scenario: Typing after a gap click inserts at the existing newline
- **WHEN** the user clicks the blank-line row between `## [Unreleased]` and `## [16.1.7]` in a changelog-like document and types text
- **THEN** the typed bytes insert at the existing separator newline so a paragraph appears between the two headings
- **AND** the following heading’s first content byte is not consumed
- **AND** the edit does not insert an extra blank line beyond the newline that was already authored

#### Scenario: Structural Enter activates an insertion line
- **WHEN** the user presses Enter from a heading in Visual Edit and the structural edit creates a new source-backed insertion line
- **THEN** the owning visual row presents the caret and accepts subsequent typed text at the exact source position regardless of whether the parser retains the newline in the heading range

#### Scenario: Intentional source caret movement preserves whitespace editing
- **WHEN** keyboard navigation or reveal logic moves the source caret into an existing whitespace-only range
- **THEN** the owning whitespace row provides the source-backed editing affordance without recomputing the document's cached Markdown-derived state

#### Scenario: Whitespace row owning the caret renders a caret line, not a source island
- **WHEN** the source caret owns a whitespace row in Visual Edit — for example after clicking it, after creating a blank line by pressing Enter, or after pressing Down or Up onto an existing blank line
- **THEN** the row paints a thin insertion caret and no border, monospace styling, or differentiated background
- **AND** a structural separator keeps paragraph-spacing extent while the caret owns it
- **AND** typed text is inserted into the canonical Markdown source at the caret position through the same dirty-state, undo/redo, autosave, and per-tab isolation paths as any other edit

#### Scenario: Whitespace row not owning the caret stays an empty line
- **WHEN** a whitespace row does not own the source caret
- **THEN** a structural separator still occupies paragraph spacing and every additional authored blank line still occupies body line height
- **AND** the row remains pointer-editable
- **AND** it does not paint an insertion caret until it owns the caret

#### Scenario: A single inter-block newline is paragraph spacing
- **WHEN** Visual Edit displays two blocks separated by exactly one newline that belongs to a whitespace row
- **THEN** that row occupies the rendered paragraph spacing and does not add a body-height blank line
- **AND** increasing paragraph spacing increases the row's occupied extent
- **AND** the source text is unchanged

#### Scenario: Newlines beyond the separator stay body lines
- **WHEN** a whitespace row between two blocks contains more than one newline
- **THEN** the first newline occupies paragraph spacing
- **AND** each remaining newline occupies one body paragraph line

#### Scenario: A normal trailing newline does not paint a blank line
- **WHEN** a block ends with its own line ending at the document end, so the only following whitespace row has an empty source range
- **THEN** Visual Edit does not paint a body-height blank line for that row
- **AND** the caret can still be placed at the document end
- **AND** an additional authored newline after that block occupies one body paragraph line

#### Scenario: Typing into a structural separator moves following content
- **WHEN** the user types a line of text into a single-newline gap between two blocks
- **THEN** the new line occupies body line height
- **AND** rendered content below that gap moves down

### Requirement: Progressive Markdown marker reveal in Visual Edit
Visual Edit SHALL keep supported paragraph, heading, list-item, and blockquote content visually rendered while it is focused. When precise editing requires Markdown syntax and Keep inline syntax hidden is off, the editor SHALL reveal only the smallest complete inline syntax group whose source mapping is proven exact, while `MarkdownDocument.text` remains the canonical representation. While Keep inline syntax hidden is on, inline reveal groups SHALL stay out of the text flow as specified by `Stable visual inline editing`. Structural prefixes of headings and list items SHALL be revealed when the caret or a selection endpoint is inside the prefix range or at the prefix end, and SHALL be revealed for the whole prefix when a heading or list item with no visible content runs owns the caret, whether or not Keep inline syntax hidden is on. Display-to-source and source-to-display mappings SHALL remain UTF-8-safe and monotonic for pointer placement, selection, keyboard navigation, platform text input, and IME caret geometry. Syntax whose mapping is nested, overlapping, byte-inexact, or otherwise ambiguous MUST use a conservative source-backed edit island. Inline caret-reveal scenarios elsewhere in this capability apply only while Keep inline syntax hidden is off; `Stable visual inline editing` governs the preference-on path.

#### Scenario: Focusing plain prose preserves visual rendering
- **WHEN** the user places the caret in plain text inside a supported visual paragraph, heading, list item, or blockquote
- **THEN** the block remains in its rendered visual style
- **AND** the entire block is not replaced by raw Markdown source

#### Scenario: Active inline syntax is revealed locally
- **WHEN** Keep inline syntax hidden is off and the caret enters exactly mapped strong, emphasis, strikethrough, or inline-code content in a supported visual block
- **THEN** the complete markers for that active inline construct are revealed together with its content
- **AND** other supported content in the same block remains visually rendered

#### Scenario: Active link exposes its destination
- **WHEN** Keep inline syntax hidden is off and the caret enters an exactly mapped inline link label or its hidden source syntax
- **THEN** the local link syntax, including its destination and optional title, becomes visible and editable
- **AND** editing it mutates the corresponding canonical Markdown source range

#### Scenario: Leaving a reveal group hides its markers without mutation
- **WHEN** the caret or selection endpoints leave a locally revealed syntax group without editing document text
- **THEN** that group returns to its rendered representation
- **AND** the document version, dirty state, undo history, and derived Markdown caches remain unchanged

#### Scenario: Selection remains source-accurate across hidden markers
- **WHEN** a Visual Edit selection crosses rendered runs separated by hidden Markdown markers
- **THEN** the visual highlight represents the selected canonical source content across projected segments
- **AND** replacement, copy, cut, and formatting actions operate on the exact source selection

#### Scenario: Keyboard navigation into a hidden marker reveals it
- **WHEN** Keep inline syntax hidden is off and source-based keyboard navigation moves the caret into a currently hidden marker range
- **THEN** the next Visual Edit render reveals the owning syntax group
- **AND** subsequent caret geometry and input use an identity-mapped visible source position

#### Scenario: Caret at heading prefix end reveals the marker
- **WHEN** the Visual Edit caret is at the end of an ATX heading prefix (the first title position, including on an empty heading)
- **THEN** the heading prefix is revealed together with any visible title text
- **AND** the heading is not replaced by a whole-block source island

#### Scenario: Title-interior caret still hides the heading prefix
- **WHEN** the Visual Edit caret is inside the visible title of a non-empty ATX heading and not inside the prefix range
- **THEN** the heading prefix remains hidden
- **AND** the heading stays in heading typography

#### Scenario: Ambiguous inline syntax remains conservative
- **WHEN** an inline construct is nested, overlapping, escaped, transformed, or otherwise lacks a proven byte-exact mapping
- **THEN** Visual Edit uses a source-backed edit island for the affected block or construct
- **AND** it does not guess a rendered-tree mutation

### Requirement: Structure-aware block editing in Visual Edit
When Visual Edit is active, Enter and Backspace SHALL apply Markdown-aware structural transitions for supported headings, blockquotes, ordered and unordered lists, and task lists. Each transition SHALL be one canonical source edit integrated with the existing selection, dirty-state, undo/redo, autosave, recovery, cache invalidation, and per-tab isolation paths. Edit, Split Preview, and Read mode behavior SHALL remain unchanged except where they already share the same source helper.

#### Scenario: Enter after heading content starts a paragraph
- **WHEN** the Visual Edit caret is in a heading and the user presses Enter
- **THEN** the source is split at the caret without copying the heading prefix to the new line
- **AND** the following line renders as a paragraph unless its source explicitly contains another block marker

#### Scenario: Enter continues a non-empty list item
- **WHEN** the caret is in a non-empty ordered, unordered, or task-list item and the user presses Enter
- **THEN** the new source line receives the appropriate list prefix
- **AND** ordered numbering advances while a new task-list item starts unchecked

#### Scenario: Enter continues or exits a blockquote
- **WHEN** the caret is in a non-empty blockquote line and the user presses Enter
- **THEN** the new source line continues the blockquote prefix
- **AND WHEN** the current blockquote line contains only its prefix and the user presses Enter
- **THEN** the empty prefix is removed and the caret exits the blockquote

#### Scenario: Enter on an empty list item exits the list
- **WHEN** a list or task-list line contains only its structural prefix and the user presses Enter
- **THEN** the empty prefix is removed instead of creating another empty item
- **AND** subsequent input produces a plain paragraph at that position

#### Scenario: Backspace at visible content start demotes the block
- **WHEN** the caret is collapsed at the first visible content position of a top-level heading, blockquote, list item, or task-list item and the user presses Backspace
- **THEN** the complete structural prefix is removed in one edit
- **AND** the remaining content becomes the corresponding less-structured or plain block without partial marker corruption

#### Scenario: Backspace at nested list start outdents first
- **WHEN** the caret is collapsed at the first visible content position of a nested list or task-list item and the user presses Backspace
- **THEN** one indentation level is removed while preserving the item prefix
- **AND** another Backspace at the resulting top-level boundary can remove the prefix

#### Scenario: Structural edit is one undoable mutation
- **WHEN** Visual Edit performs a structural Enter or Backspace transition
- **THEN** one Undo restores the prior Markdown source and selection
- **AND** Redo reapplies the same transition through the existing history path

#### Scenario: Continued list row is visible immediately
- **WHEN** Enter continues a list item, including the final item before blank lines
- **THEN** the new empty item occupies a visible row below the preceding item and the painted caret moves into that row
- **AND** typing fills that item, another Enter on the empty item exits the list, and Undo restores the prior source and caret
- **AND** this holds for ordered, unordered and task lists with LF and CRLF source

#### Scenario: Exiting an empty list item preserves the visible caret row
- **WHEN** Enter removes a newly continued empty item's prefix after the first, middle or last list item
- **THEN** the blank row remains visible and the caret does not return to the previous item's text
- **AND** each subsequent Enter visibly advances the caret to a new source-backed row
- **AND** list items containing inline links retain the same blank-row caret behavior

### Requirement: Affinity-aware Visual Edit caret
Visual Edit SHALL preserve which canonical source side owns a collapsed caret when hidden Markdown syntax maps multiple source positions to one display boundary. Pointer placement, Left/Right navigation, local marker reveal, and subsequent text input SHALL resolve that boundary consistently without corrupting or silently crossing inline formatting.

#### Scenario: Pointer placement at a hidden marker boundary is deterministic
- **WHEN** the user clicks a display boundary shared by formatted content and hidden opening or closing syntax
- **THEN** Visual Edit records a deterministic upstream or downstream caret affinity together with the canonical source offset
- **AND** repainting the unchanged projection preserves the same visual caret side

#### Scenario: Arrow navigation traverses a revealed delimiter
- **WHEN** local Markdown delimiters are revealed and the user presses Left or Right across an opening or closing delimiter
- **THEN** the caret advances through the corresponding UTF-8-safe source boundaries in the requested direction
- **AND** the caret does not stall or jump to an unrelated inline run

#### Scenario: Typing at a formatted-span boundary respects affinity
- **WHEN** the caret is visually collapsed at the start or end boundary of formatted content and the user types
- **THEN** the insertion occurs at the canonical source side represented by the current affinity
- **AND** text is not unintentionally included in or excluded from the formatted span

#### Scenario: Unambiguous movement clears stale affinity
- **WHEN** the caret moves to a source/display position with one exact mapping or the document version changes
- **THEN** stale boundary affinity is cleared or revalidated against the new projection
- **AND** source offsets remain clamped to valid UTF-8 boundaries

### Requirement: Layout-aware Visual Edit navigation
When Visual Edit is active, vertical and line-boundary navigation SHALL follow the painted visual layout rather than only logical Markdown source lines. Up/Down and their selection variants SHALL retain a preferred horizontal coordinate across wrapped lines and adjacent visual blocks, while Home/End SHALL target the active painted line in rendered content. Vertical navigation SHALL treat a blank-line (`Whitespace`) row as a navigation stop: moving Up from the lower rendered block and moving Down from the upper rendered block SHALL both land on an existing offset inside the gap row so the user can type into that authored blank line from either direction. A subsequent vertical move SHALL continue into the rendered block on the far side, or walk additional painted lines inside a multi-line whitespace row, while preserving the preferred horizontal coordinate. Leading and trailing blank lines at the document edge SHALL remain reachable the same way instead of becoming a dead no-op.

#### Scenario: Up and Down traverse wrapped visual lines
- **WHEN** a rendered paragraph or other editable visual block wraps onto multiple painted lines
- **AND** the user presses Up or Down
- **THEN** the caret moves to the closest valid source-backed position on the adjacent painted line
- **AND** it does not skip directly to the previous or next logical Markdown line

#### Scenario: Vertical navigation retains preferred horizontal position
- **WHEN** the user presses Up or Down repeatedly across painted lines with different lengths
- **THEN** Visual Edit retains the initial preferred horizontal coordinate
- **AND** each target is the closest valid caret position on that line

#### Scenario: Vertical navigation crosses visual blocks
- **WHEN** Up or Down moves past the first or last painted line of the active visual block
- **THEN** the caret moves to the closest source-backed position in the adjacent visual block
- **AND** a virtualized target row is revealed before the pending movement is completed

#### Scenario: Vertical navigation lands on a blank-line row between content blocks
- **WHEN** the user presses Up from a paragraph whose rendered block above is separated by a blank-line `Whitespace` gap row (for example a heading above, paragraph below)
- **OR** the user presses Down from a heading whose rendered block below is separated by a blank-line gap row
- **THEN** the caret lands on an existing offset inside the gap row (`Whitespace.source_range.start` for a single-newline gap)
- **AND** the gap row becomes the caret-owning row and accepts subsequent typed text at that source position through the standard source-backed input path
- **AND** the resolved target does not land on the start offset of the lower rendered block when that byte is outside the whitespace range
- **AND** the preferred horizontal coordinate is retained across the gap-row crossing

#### Scenario: A second vertical move continues past the gap row
- **WHEN** the caret already owns a blank-line gap row and the user presses Up (or Down) again
- **THEN** the caret moves into the rendered block on the far side of the gap, or onto the next painted line if the whitespace row covers multiple newlines
- **AND** the preferred horizontal coordinate is retained across the crossing

#### Scenario: Up from the start of a paragraph whose line above is a heading
- **WHEN** the caret is at the first source offset of a paragraph (paragraph start) and the user presses Up
- **AND** the block immediately above is a blank-line gap row
- **THEN** the caret moves onto the gap row instead of staying at the paragraph start or jumping into the heading
- **AND** subsequent typed text inserts at the gap row's source position

#### Scenario: A blank line is reachable by arrows as well as click and Enter
- **WHEN** the user wants to type into an existing blank line between two rendered blocks
- **THEN** the caret reaches that `Whitespace` row by clicking it, by pressing Up or Down onto it, or by pressing Enter, and the row becomes the caret-owning row that accepts typed text at its source position
- **AND** a single Up or Down from an adjacent content block parks on the blank line instead of skipping it

#### Scenario: A vertical move reaches a leading or trailing blank line at the document edge
- **WHEN** the only rows beyond the active block in the move direction are blank-line gap rows up to the start or end of the document
- **THEN** the move lands on an existing offset inside the gap row (`Whitespace.source_range.start` for a single-newline gap) instead of becoming a dead no-op

#### Scenario: Selection navigation uses visual targets
- **WHEN** the user invokes Select Up or Select Down in Visual Edit
- **THEN** the selection head uses the same layout-aware target as ordinary vertical movement
- **AND** the canonical source selection remains normalized and UTF-8 safe

#### Scenario: Home and End use the painted line in rendered content
- **WHEN** the Visual Edit caret is in a wrapped rendered line and the user presses Home or End
- **THEN** the caret moves to the first or last valid source-backed position of that painted line
- **AND** explicit source islands retain source-line Home/End behavior

### Requirement: Visual Edit IME composition fidelity
Visual Edit SHALL treat the active IME marked range as first-class projection and rendering state. The marked source SHALL remain visibly identified, precisely mapped, and correctly positioned for the platform candidate window throughout composition, including UTF-16 input containing CJK text, emoji, or combining characters. A live composition SHALL retain its semantic undo capture across candidate-selection pauses, independently of the ordinary typing coalescing timeout.

#### Scenario: Marked text is visible in the mixed projection
- **WHEN** an IME composition creates or updates a non-empty marked range inside rendered inline content
- **THEN** Visual Edit reveals any exact containing syntax needed to identity-map the marked source
- **AND** the painted marked range uses the platform composition underline without losing its inline content

#### Scenario: Candidate geometry follows the active marked range
- **WHEN** GPUI requests bounds for the active composition after the owning visual row has been laid out
- **THEN** Visual Edit returns geometry derived from the requested projected range
- **AND** the surface-level fallback is used only while exact row geometry is unavailable

#### Scenario: One IME composition is one undoable action
- **WHEN** an IME session produces multiple intermediate marked-text replacements and then commits
- **THEN** one Undo restores the source and selection from before that composition began
- **AND** one Redo reapplies the committed composition result

#### Scenario: Candidate-selection pauses preserve the same undo entry
- **WHEN** the user pauses longer than the ordinary typing capture timeout while choosing candidates or between marked-text updates, then commits
- **THEN** the whole live composition remains one undo entry
- **AND** Undo restores pre-composition source rather than an intermediate Pinyin or marked-text value

#### Scenario: UTF-16 composition remains UTF-8 safe
- **WHEN** IME replacement or selection ranges include CJK text, emoji, or combining characters
- **THEN** boundary conversion, projection, and marked-range painting resolve to valid canonical UTF-8 boundaries
- **AND** no partial code point is inserted, selected, or underlined

### Requirement: Semantic text-input undo grouping
The editor SHALL group compatible contiguous text input into semantic undo entries while preserving atomic boundaries for composition, selection replacement, paste, formatting, structural commands, table commands, mode/tab changes, and explicit undo/redo. Grouping SHALL remain isolated per document tab and SHALL preserve exact source and selection restoration.

#### Scenario: Contiguous typing coalesces within the capture window
- **WHEN** consecutive ordinary text insertions occur within the configured coalescing window at the preceding collapsed caret with no intervening boundary
- **THEN** one Undo removes the compatible typing group
- **AND** one Redo restores the complete group and its resulting selection

#### Scenario: Atomic command terminates a typing group
- **WHEN** paste, formatting, structural Enter/Backspace, a table command, selection replacement, mode/tab change, or another atomic command follows ordinary typing
- **THEN** the atomic command and preceding typing are separate undo entries

#### Scenario: Caret discontinuity terminates a typing group
- **WHEN** the caret or selection moves so the next insertion is not contiguous with the preceding text input
- **THEN** the next input starts a new undo group
- **AND** Undo restores each location independently

#### Scenario: Undo grouping is isolated per tab
- **WHEN** the user types in one document tab, switches tabs, and edits another document
- **THEN** each tab retains its own pending group and undo/redo history
- **AND** switching tabs cannot merge entries or restore source in the wrong document

### Requirement: Stable source-mapped visual block identity
Every derived Visual Edit block SHALL carry an opaque, non-persisted identity that remains stable across document versions when the block is proven to descend from the same source block either unchanged or as a 1:1 in-place successor of the same kind. Identity SHALL be independent from the block's current byte range and SHALL NOT replace canonical source ranges for editing. Identity SHALL NOT be reused across splits, merges, kind changes, or ambiguous reparses.

Cached per-row layout measurements (such as virtualized-list row heights and scroll anchoring) MAY be reused for identity-preserved rows. A row whose rendered geometry depends on source content that can change without changing the block's identity — a whitespace row whose height follows its covered blank-line count — SHALL have its cached measurements invalidated and re-measured whenever that height-relevant signature changes, even though the block identity remains stable.

#### Scenario: Prefix edit preserves shifted suffix identity
- **WHEN** a localized edit changes one block and shifts later unchanged blocks by a byte delta
- **THEN** each proven unchanged suffix block retains its prior visual block identity
- **AND** its source ranges are shifted to the exact current canonical offsets

#### Scenario: Changed block receives new identity
- **WHEN** a source edit splits, merges, changes the kind of a visual block, or has ambiguous edit lineage
- **THEN** each affected resulting block receives a fresh identity rather than inheriting stale layout or navigation state

#### Scenario: Repeated equal blocks remain occurrence-safe
- **WHEN** a document contains multiple textually equal blocks and an edit affects only one occurrence
- **THEN** identity reuse follows source-edit lineage and occurrence order
- **AND** an unchanged occurrence is not confused with the edited occurrence solely because their text hashes match

#### Scenario: Local edit invalidates only affected visual rows
- **WHEN** stable identities prove that visual rows outside an edited region are unchanged
- **THEN** the virtualized Visual Edit list splices only rows whose identity or height signature actually changed
- **AND** cached row heights and scroll anchoring state remain reusable for identity-preserved rows whose geometry is determined by their proven-unchanged content

#### Scenario: Identity and incremental cache remain ephemeral
- **WHEN** a document is saved, reopened, recovered, cloned for undo, or replaced wholesale
- **THEN** visual identities and incremental region caches are rebuilt rather than persisted
- **AND** Markdown file contents and undo snapshot formats remain unchanged

#### Scenario: In-place same-kind edit preserves identity
- **WHEN** a localized edit rewrites text inside one visual block without splitting it, merging it, or changing its kind
- **THEN** that successor retains its prior visual block identity
- **AND** the virtualized Visual Edit list does not splice that row solely because its source bytes changed
- **AND** later unchanged blocks still retain their identities

#### Scenario: Split, merge, or kind change receives new identity
- **WHEN** an edit splits, merges, or changes the kind of a visual block, or ambiguously reparses it
- **THEN** every affected resulting block receives a new identity
- **AND** stale row layout, navigation, or widget state is not attached to it

#### Scenario: Height-mutable row does not reuse a stale cached height
- **WHEN** a whitespace row keeps its visual block identity while the blank-line count it covers changes — for example repeated Enter at the document tail
- **THEN** the virtualized list re-measures that row instead of reusing its previously cached height
- **AND** the list's total content height and scroll extent reflect the whitespace row's current true height, including when the row is outside the currently visible range

### Requirement: Mixed Markdown images stay inline with adjacent prose
When a paragraph, heading, quoted paragraph, or list item contains a Markdown image together with any other prose in the same construct, Visual Edit, Read mode, and Split Preview SHALL present the image as an inline atom on the same visual line as the adjacent text (wrapping only when the line does not fit). The authored `![alt](url)` bytes SHALL belong only to that atom. Those surfaces SHALL NOT stack the image on its own row above leftover prose, SHALL NOT paint the complete image syntax as a source island under the preview, and SHALL NOT leak alt text or the destination URL as ordinary copy. Image-only paragraphs and images separated by a blank line remain block-level image rows with the existing image presentation.

#### Scenario: Leading same-line image plus trailing prose

- **WHEN** the document contains a paragraph of the form `![alt](url)trailing text`
- **THEN** Read mode and Split Preview show the image and the trailing text on the same line
- **AND** Visual Edit shows the same inline layout in one paragraph row
- **AND** the complete authored `![alt](url)` syntax does not appear as a source island or as visible copy under the preview while the atom is unfocused

#### Scenario: Text surrounding an image on one line

- **WHEN** the document contains `text ![alt](url) more`
- **THEN** Visual Edit, Read mode, and Split Preview keep leading text, the image atom, and trailing text in one prose row
- **AND** no row is force-marked as an unsupported source island due to range overlap

#### Scenario: Heading, quote, and list item keep the parent construct

- **WHEN** a heading, a blockquote paragraph, or a list item starts with or contains a mixed Markdown image and trailing prose
- **THEN** the image stays an inline atom inside that heading, quoted paragraph, or list item
- **AND** a list item does not emit a second bullet or a continuation paragraph
- **AND** quoted rows keep the same quote boundary

#### Scenario: Image-only and blank-line-separated images stay block-level

- **WHEN** Visual Edit, Read mode, or Split Preview displays a paragraph that is only a Markdown image, or a prose paragraph separated from an image by a blank line
- **THEN** the image still renders as a block-level image row
- **AND** the prose paragraph (when present) remains a separate row whose source range does not overlap the image

### Requirement: YAML front matter is a collapsible Visual Edit header
Visual Edit SHALL present a leading YAML `---` / `...` front-matter region as a rendered document-header row, not as a FrontMatter source island. The row SHALL carry a payload editor whose exact range is the complete authored header including opening and closing delimiters. While collapsed, the header SHALL show a localized YAML label and the parsed `title` when one exists. Focusing the row, expanding the source toggle, or placing the caret in the header SHALL reveal the YAML source through the collapsible payload editor. Invalid YAML SHALL remain editable in that editor and SHALL NOT demote the row to source-island chrome. Showing, collapsing, or hovering the header SHALL NOT increment document version or invalidate per-version derived caches. TOML and JSON front matter remain undetected.

#### Scenario: Valid YAML header stays rendered
- **WHEN** the document starts with `---\ntitle: Demo\n---\n\nBody`
- **THEN** Visual Edit derives a FrontMatter block covering the YAML region
- **AND** the block has a FrontMatter payload editor and no FrontMatter source island
- **AND** the collapsed chrome includes the parsed title `Demo`

#### Scenario: Invalid YAML still edits as header source
- **WHEN** the document starts with `---\n: not mapping\n---\n`
- **THEN** Visual Edit still presents a FrontMatter payload editor over the authored header
- **AND** the row is not a source island

#### Scenario: Header interaction is version-stable
- **WHEN** the user expands, collapses, or hovers the YAML header without editing text
- **THEN** the document version and per-version derived caches stay unchanged

### Requirement: Reference-style block images stay rendered when focused
Visual Edit SHALL treat single-line reference-style Markdown block images (`![alt][label]`, collapsed `![alt][]`, or shortcut `![alt]`) as rendered images while focused or selected. Exact authored range metadata SHALL remain available to checked operations, but no collapsible image source payload or source toggle SHALL be mounted. Width/alignment controls SHALL remain unavailable for reference syntax. Image Properties SHALL preserve source on opening, cancel and no-op confirmation; explicit changed properties MAY convert only the selected occurrence to inline syntax, preserving other occurrences and definitions. Whole-document Source mode remains the raw editing surface for unprovable forms.

#### Scenario: Focused reference image keeps the picture
- **WHEN** Visual Edit shows `![alt][asset]` with a later `[asset]: pic.png` definition and the user focuses/selects the picture
- **THEN** the rendered picture remains visible without raw Markdown or a source-toggle button
- **AND** Properties provides the supported context editing path

#### Scenario: Shortcut and collapsed reference forms are proven
- **WHEN** a single-line shortcut or collapsed image is parsed as a block image
- **THEN** it retains exact authored range metadata and the same rendered-only image context behavior

#### Scenario: Presentation controls stay inline-only
- **WHEN** the focused image is reference-style
- **THEN** width and alignment controls are unavailable and cannot rewrite the reference span
- **AND** explicit property confirmation affects only its captured occurrence as one undoable edit

### Requirement: Ragged GFM tables keep cell editors
When a GFM table’s body or header rows have fewer or more cells than the separator, Visual Edit SHALL still attach a Table cell editor and SHALL keep the best-effort grid while focused. Missing cells SHALL map to empty UTF-8-safe insertion ranges at the end of that row’s authored content (before the newline). Extra cells SHALL remain editable. Visual Edit SHALL NOT demote a parseable ragged table to a Table source island solely because cell counts differ. Structural toolbar edits continue to replace the complete table source as one undoable mutation.

#### Scenario: Short body row stays a focused grid
- **WHEN** the document contains `| A | B | C |\n| --- | --- | --- |\n| 1 | 2 |`
- **THEN** Visual Edit derives a Table editor whose cell count matches the logical grid (including an empty third body cell)
- **AND** focusing the table does not paint source-island chrome

#### Scenario: Extra cells remain editable
- **WHEN** a body row has more pipe cells than the separator
- **THEN** those extra cells still have source ranges
- **AND** the table is not an island

### Requirement: Math Pending and Error keep the payload editor
Visual Edit SHALL present display and fenced math whose KaTeX (or equivalent) cache entry is Pending or Error through the math payload editor, with the payload forced visible until the render is Ready. Visual Edit SHALL NOT replace that block with source-island chrome because the formula has not rendered or has failed to render. If delimiter/payload bounds cannot be split, the payload editor SHALL cover the complete authored math span. Caret, hover, and expand/collapse of the payload SHALL NOT increment document version.

#### Scenario: Failed display math stays an editor
- **WHEN** a `$$…$$` or fenced math block’s render entry is Error
- **THEN** Visual Edit shows the error message and the LaTeX payload editor
- **AND** the block is not a source island

#### Scenario: Pending display math stays an editor
- **WHEN** a display math block’s render entry is Pending
- **THEN** Visual Edit shows the pending status and the payload editor
- **AND** the block is not a source island

### Requirement: Maintained Visual Edit support classification
The repository SHALL maintain a current Visual Edit WYSIWYG coverage matrix that classifies every user-visible Markdown construct into exactly one of three classes: **rendered WYSIWYG** (the construct is shown in its rendered form, including dedicated field/payload editors for code, math, diagrams, images, YAML front matter, HTML blocks, and tables whose editors ARE the rendered form), **progressive-reveal WYSIWYG** (the construct is rendered by default and reveals its smallest complete source syntax group when the caret enters it — inline formatting, links, inline math, structural prefixes), or **WYSIWYG coverage gap** (the construct currently shows raw source and is tracked under the `WYSIWYG coverage roadmap` for closure by a future change). The matrix SHALL name the canonical editable range and the verification evidence for each rendered/reveal class, and SHALL name the roadmap priority and implementation seam for each gap. The matrix SHALL agree with the stable requirements and the implemented `VisualBlock`/`VisualBlockEditor` behavior. Empty ATX headings and empty list items SHALL be classified as rendered WYSIWYG with progressive-reveal structural prefixes, not as coverage gaps. The matrix SHALL record that Keep inline syntax hidden, when on, keeps inline progressive-reveal constructs rendered and edits their non-visible source through the off-flow editors in `Stable visual inline editing`, while structural prefixes stay progressive-reveal.

#### Scenario: Contributor evaluates current WYSIWYG coverage
- **WHEN** a contributor reads the Visual Edit WYSIWYG coverage matrix
- **THEN** it distinguishes rendered WYSIWYG constructs (prose, headings including empty ATX headings, code including indented code blocks and unclosed or malformed fences, math including Pending/Error payload editors, diagrams, images including reference-style block images, tables including ragged grids, YAML front matter, lists and task lists including empty list items and clickable Visual Edit checkboxes, footnote definitions and references, definition lists, blockquotes, alerts, rules, HTML blocks), progressive-reveal WYSIWYG constructs (inline formatting, links, inline math, escaped punctuation, decoded HTML entities, supported inline HTML, structural prefixes, heading attributes), and open WYSIWYG gaps (multiline or otherwise unprovable images, residual unsupported gaps)
- **AND** it explains that canonical Markdown remains the single persisted representation and that no construct is edited through a parallel rendered tree
- **AND** it explains that Keep inline syntax hidden leaves inline progressive-reveal constructs rendered and moves their source editing off the line

#### Scenario: A new visual block behavior is proposed
- **WHEN** a proposal changes how a Markdown construct is presented or edited in Visual Edit
- **THEN** the proposal selects one of the three coverage classes for the construct
- **AND** if the proposal moves a construct out of the gap class, it updates the matrix and the `WYSIWYG coverage roadmap`
- **AND** implementation and documentation cannot be considered complete until the matrix and invariant evidence are updated

### Requirement: Rendered math preserves selection, mapping, and copy
In Split Preview, Read, and Visual Edit, rendered inline math SHALL participate in prose layout as a single measured atom aligned to the surrounding text baseline, and display math SHALL participate as a source-mapped block. Pointer hit testing and selection SHALL resolve math to its byte-exact authored source boundaries rather than internal rendered glyphs. Copying a selection containing math as plain text or Markdown SHALL preserve the complete authored math syntax in document order; copying as HTML SHALL use the same safe static-math semantics as HTML export.

#### Scenario: Inline math aligns and wraps atomically
- **WHEN** a prose line contains text before and after inline math
- **THEN** the formula baseline aligns with the surrounding text and participates in line wrapping as one indivisible atom
- **AND** adjacent text retains its source mapping

#### Scenario: Drag selection crosses a formula
- **WHEN** the user drag-selects preview content from text before an inline formula to text after it
- **THEN** the selection covers the complete formula atom and never a partial internal glyph range
- **AND** no document or derived-cache state is mutated

#### Scenario: Source-preserving copy includes delimiters
- **WHEN** a preview or Visual Edit selection containing math is copied as plain text or Markdown
- **THEN** the clipboard includes the complete authored `$...$`, `$$...$$`, or fenced `math` syntax at that source position
- **AND** the payload is not replaced by a Unicode approximation

#### Scenario: Formula hit testing maps to safe boundaries
- **WHEN** the user clicks the leading or trailing half of an unfocused inline formula in Visual Edit
- **THEN** the caret resolves to the corresponding source boundary or activates the complete source-backed group
- **AND** it is never placed inside an unrepresented rendered glyph tree

#### Scenario: Read mode remains non-editable
- **WHEN** the user selects or copies a rendered formula in Read mode
- **THEN** source-preserving copy is available
- **AND** typing, cut, paste, or pointer interaction cannot mutate the document

### Requirement: Visual Edit SHALL provide selection-contextual formatting controls
When Visual Edit owns a non-empty, exactly source-mapped text selection, Markion SHALL present contextual controls for strong emphasis, emphasis, inline code, and link editing. A selection that lies entirely inside one Visual Edit table cell’s exact source range SHALL be treated as exactly source-mapped for those controls, even though the table block’s `editable_runs` are empty. Invoking a control SHALL use the existing canonical Markdown mutation, semantic undo, selection, autosave, and exact UTF-8 source paths. Merely showing, moving, or dismissing the controls SHALL NOT change document state or invalidate derived caches. A selection that crosses a table cell boundary or a `|` delimiter SHALL NOT present an unsafe contextual mutation.

#### Scenario: Selection toolbar formats visual text
- **WHEN** the user selects exactly mapped prose in Visual Edit and invokes Bold, Italic, or Inline Code from the contextual controls
- **THEN** the corresponding canonical Markdown markers are changed through one semantic command
- **AND** one Undo restores the prior source and selection

#### Scenario: Table cell selection is format-safe
- **WHEN** the user selects a non-empty range fully inside one Visual Edit table cell and invokes Bold from the contextual controls
- **THEN** only that cell’s selected bytes are wrapped
- **AND** one Undo restores the prior source and selection

#### Scenario: Ambiguous selection stays conservative
- **WHEN** a selection crosses an ambiguous or source-island boundary, or crosses a GFM table cell boundary
- **THEN** Markion does not present an unsafe contextual mutation for that range
- **AND** raw source editing remains available

### Requirement: Links SHALL have an exact source-backed visual editor
Creating an exactly mapped inline link SHALL provide a visual editor for label, URL, and optional title. While Keep inline syntax hidden is off, focusing that link SHALL reveal its source in the line. While Keep inline syntax hidden is on, caret focus SHALL keep the link rendered, and the same editor SHALL open from the Insert Link command or the rendered link's context-menu action, including for a simple HTML anchor as specified by `Stable visual inline editing`. Submitting the editor SHALL serialize one valid inline Markdown link for a Markdown link, or preserve the HTML anchor form for a simple HTML anchor, and apply it as one source mutation. Canceling or changing focus SHALL leave the authored source byte-for-byte unchanged. The floating form SHALL fit the available window width. Its fields SHALL contain their values and reveal the active caret as the user navigates through long text. An outside pointer press SHALL dismiss the form without applying its draft and allow the underlying interaction. Reference-style, malformed, or crossing links SHALL retain conservative source editing.

#### Scenario: Selected text creates a link
- **WHEN** the user selects exactly mapped visual prose, opens the link editor, enters a URL and optional title, and confirms
- **THEN** the selected text becomes the link label in one canonical-source mutation
- **AND** the resulting selection and source ranges remain UTF-8 safe

#### Scenario: Existing inline link is edited
- **WHEN** the caret is within an exactly mapped inline link and the user changes its URL or title
- **THEN** the complete link source is replaced once while preserving its visible label unless edited
- **AND** one Undo restores the complete prior link and selection

#### Scenario: Link edit is canceled
- **WHEN** the user dismisses the visual link editor with Cancel or Escape
- **THEN** document text, version, dirty state, selection, undo history, and derived cache identity remain unchanged

#### Scenario: Long link values stay inside the editor
- **WHEN** the form opens with a label, URL, or optional title wider than its field
- **THEN** each value stays inside its field and the form fits the available window width
- **AND** moving the caret to either end shows that part of the full value

#### Scenario: An outside click dismisses the link form
- **WHEN** the user clicks prose in the same paragraph or in another paragraph while the form is open
- **THEN** the form closes without writing its draft and the click places the document caret normally

### Requirement: Visual Edit SHALL provide a complete slash-command block palette
When a collapsed Visual Edit caret follows a valid slash query in an eligible editable text block or blank line, Markion SHALL show a localized, filtered command palette. The palette SHALL provide Text, Heading 1 through Heading 5, Bulleted List, Numbered List, Task List, Quote, Code Block, Divider, Table, Link, Formula, and Image commands. Heading 6 SHALL NOT appear in slash completion, including filtered results; other heading-formatting entry points SHALL retain their existing supported levels. Formatting commands SHALL appear as compact buttons in a grid with localized tooltips and an active-command caption. Button spacing SHALL be tighter than the initial compact palette. Table, Link, Formula, and Image SHALL appear as separated labeled insertion actions. The palette SHALL use the active theme and remain anchored near the source without inserting document layout space. Up and Down SHALL change the active result, Enter SHALL apply it, Escape SHALL close the palette without changing source, and pointer selection SHALL apply the same command. Confirmation SHALL replace only the slash marker and query through one canonical UTF-8-safe source edit, preserving following paragraph content and line endings. Standalone block templates SHALL separate remaining same-line content from their closing delimiter.

#### Scenario: Slash query filters commands
- **WHEN** the user types `/hea` on an otherwise empty Visual Edit block
- **THEN** the palette shows the matching localized heading commands
- **AND** typing or navigating the palette does not create a parallel document value

#### Scenario: Keyboard confirmation is one edit
- **WHEN** the user selects Heading 2 with the keyboard and presses Enter
- **THEN** the slash query becomes an H2 Markdown block with the caret at its editable content position
- **AND** one Undo restores the exact slash query and selection

#### Scenario: Escape preserves canonical source
- **WHEN** the slash palette is open and the user presses Escape
- **THEN** the palette closes without changing document version, source, selection, history, or derived-cache identity

#### Scenario: Stale slash target is rejected
- **WHEN** the document version or query range changes before a palette command is confirmed
- **THEN** the palette closes without guessing a mutation

#### Scenario: Compact pointer controls retain every command
- **WHEN** an unfiltered slash palette opens
- **THEN** every listed palette action is reachable through its compact button or labeled insertion action
- **AND** pointer confirmation uses the same canonical edit as keyboard confirmation

#### Scenario: Slash before existing paragraph content
- **WHEN** the user types `/` at the start of a paragraph containing spaces, CJK text, or inline Markdown after the caret
- **THEN** the palette opens with an empty query
- **AND** selecting Heading 2 preserves that existing content after the new heading prefix
- **AND** one Undo restores the exact slash, existing text, and caret

#### Scenario: Slash opens insertion settings without editing
- **WHEN** the user chooses Link, Formula, or Image from slash completion
- **THEN** the corresponding settings editor opens against the marker/query range
- **AND** source, selection, version, undo history, dirty state, and derived caches are unchanged
- **AND** canceling leaves the original slash query intact without immediately reopening completion

#### Scenario: Confirm insertion settings once
- **WHEN** the user enters a link label/URL/title, a LaTeX formula, or image settings and confirms
- **THEN** the confirmed content replaces only the captured marker/query in one undoable edit
- **AND** existing paragraph content and authored line endings remain intact
- **AND** a stale captured document version is rejected

#### Scenario: Local image file uses the slash insertion target
- **WHEN** the user chooses a local image file from slash Image settings
- **THEN** the existing configured resource policy imports or references it at the captured query range
- **AND** canceling the file chooser does not delete the query or modify source

### Requirement: Visual Edit SHALL support exact block transformations and operations
A supported Visual Edit block SHALL expose compact block commands to turn it into Text, Heading 1 through Heading 5, Bulleted List, Numbered List, Task List, Quote, Code Block, Divider, or Table, and to Copy, Cut, Duplicate, Move Up, Move Down, Add Below or Delete it. Suitable prose targets SHALL also offer Paste and inline Link, Formula and Image settings through existing clipboard/editor/resource behavior. The ordinary Insert flyout SHALL provide display formula insertion. Image targets SHALL retain width/alignment presets and Image Properties, replacement, save and upload actions. The right-click/keyboard menu SHALL retain block transforms, duplication, movement, insertion below and explicitly labeled Delete Block alongside fine editing. Each command SHALL use its own captured scope: block commands target the clicked block, while ordinary clipboard and inline editing target the selected content or exact pointer/caret location. Grip commands SHALL retain whole-block clipboard semantics. Both menus SHALL share the compact style of slash completion: direct buttons, localized tooltips, grouped labeled insertion actions and separated destructive Delete. Heading/list controls SHALL be directly reachable without format submenus, while image scaling SHALL use its contextual flyout, and the current block type and unavailable operations SHALL remain visibly identified. H6 SHALL remain supported through other established heading-formatting entry points.

Right-clicking an eligible block SHALL open the ordinary editing menu without collapsing or expanding the current exact text/content selection; the keyboard context-menu action SHALL open the same editing catalog near the caret. Grip selection, drag behavior and the existing automatic-menu preference SHALL be preserved. Every enabled command SHALL be reachable by pointer and keyboard. Both menus SHALL render above all Visual Edit rows and media, remain anchored near the invoking pointer or caret inside the usable viewport, and keep overflow commands reachable through menu-local scrolling and keyboard navigation. Showing, positioning, navigating, scrolling within, or dismissing a menu SHALL NOT change source, document version, selection, history, dirty state, or derived-cache identity. Every operation SHALL validate current document identity/version and exact ownership; source-changing operations SHALL use the canonical mutation/undo path and preserve unrelated bytes, line endings, persistence/recovery behavior, tab isolation and cache invariants.

Editing context menus specialize this catalog with top-level prose/heading/block format and whole-block controls before selection editing, a bottom Insert flyout, and separate table Row/Column flyouts with whole-table operations at the root. Images use Properties and supported scaling/alignment/resource commands. Whole-unit actions explicitly name the current table/image/heading/paragraph. Grip command grids remain directly available. This organization supersedes the earlier contextual format and combined Table flyouts.

#### Scenario: Heading turns into a task item
- **WHEN** the user transforms an exactly mapped heading into a Task List block
- **THEN** only the proven structural marker is replaced with canonical unchecked-task Markdown
- **AND** inline authored content and UTF-8 text remain byte-identical

#### Scenario: Code block turns into text
- **WHEN** a closed exactly mapped fenced code block is transformed to Text
- **THEN** its payload becomes paragraph source and the fence metadata is removed in one edit
- **AND** an unclosed or ambiguous fence is not transformed speculatively

#### Scenario: Duplicate and delete are atomic
- **WHEN** the user duplicates or deletes a supported block
- **THEN** the complete exact block source and deterministic separator whitespace are duplicated or removed
- **AND** one Undo restores the prior source and selection

#### Scenario: Stale or ambiguous transform is rejected
- **WHEN** a block event carries a stale version/identity/range or the source ownership overlaps an ambiguous nested structure
- **THEN** no source, history, document version, or cache identity changes
- **AND** complete source editing remains available

#### Scenario: Block menu overlays later visual content
- **WHEN** the user opens a supported block's operation menu where its bounds overlap following headings, formatted prose, an image, or another Visual Edit row
- **THEN** the complete menu background and commands paint above the overlapping document content
- **AND** underlying content cannot visually obscure the menu or receive pointer actions within its bounds

#### Scenario: Block menu stays reachable near viewport edges
- **WHEN** the user opens the block-operation menu with insufficient space below or beside its invoking control
- **THEN** the panel flips or is constrained within the usable viewport
- **AND** overflow commands remain reachable through menu-local scrolling and keyboard navigation without scrolling the document

#### Scenario: Block menu dismissal is presentation-only
- **WHEN** the user dismisses an open block menu with Escape, an outside action, document scrolling, a tab or mode change, or stale-target invalidation
- **THEN** it closes without changing source, document version, selection, history, dirty state or derived-cache identity

#### Scenario: Right-click targets a non-caret block without collapsing selection
- **WHEN** Visual Edit owns an exact non-empty text selection and the user right-clicks another eligible block
- **THEN** the editing menu preserves the canonical selection and its editing actions target that selection rather than the clicked block
- **AND** more specific child interactions consuming the right-click are not replaced by the generic menu

#### Scenario: Keyboard context action opens an operable block menu
- **WHEN** the caret owns an eligible Visual Edit block and the user invokes the keyboard context-menu action
- **THEN** the compact editing menu opens near the painted caret or a bounded surface fallback and targets the current selection or caret, while block commands retain their independently captured block target
- **AND** Up, Down, Left, Right, Enter and Escape navigate, confirm or dismiss without mutating source before confirmation

#### Scenario: Compact transform groups expose every current block type
- **WHEN** the user opens the combined right-click/keyboard menu or block commands from an enabled ordinary grip click
- **THEN** Text, H1–H5 and list/quote/code/divider controls appear directly in a compact grid consistent with slash completion
- **AND** Table, insertion settings, clipboard/block actions and separated Delete remain reachable according to target availability

#### Scenario: Insertion settings preserve the clicked block and source until confirmation
- **WHEN** the user activates inline Link, Formula or Image settings from a valid prose block menu
- **THEN** settings target the exact selected text in that block, otherwise its editable caret position, otherwise its editable content end
- **AND** opening/canceling preserves source, selection, version, history, dirty state and derived-cache identity
- **AND** confirmation replaces only the captured range through existing source-backed editors/resources and one Undo restores the source

#### Scenario: Paste affects the clicked block
- **WHEN** the user invokes Paste on a valid prose target while the original caret or selection belongs to another block
- **THEN** the existing clipboard command inserts at the resolved editable target in the clicked block
- **AND** unrelated text and line endings remain intact and one Undo restores the prior source

#### Scenario: Image menu retains practical controls
- **WHEN** an exactly mapped image block menu opens, or an image is right-clicked without an active text/content selection
- **THEN** width and alignment presets are compact direct controls and Image Properties, replacement, save, upload and block operations remain reachable
- **AND** unavailable or stale image operations do not guess a mutation

### Requirement: Visual Edit SHALL support source-safe block reordering
Supported non-overlapping Visual Edit source units SHALL be reorderable through Move Up, Move Down, and a hover/focus-only drag grip with before/after drop targets. A complete list parent SHALL carry its nested descendants; a quote group and a contiguous block selection SHALL move as complete source units. The drag grip SHALL be positioned outside normal document content flow and SHALL NOT alter content width, row height, or wrapping when shown, hidden, or dragged. All reorder paths SHALL use the same exact source-unit operation, SHALL preserve moved source bytes and deterministic separator whitespace, and SHALL create one undo entry. Drops inside the moved subtree, overlapping ownership and stale targets SHALL be rejected. Safe list indentation changes SHALL apply to the complete selected subtree.

#### Scenario: Block moves with button action
- **WHEN** the user invokes Move Down on a supported paragraph before another supported block
- **THEN** the two source units exchange order without altering either block's authored bytes
- **AND** selection follows the moved block and one Undo restores the previous order

#### Scenario: Drag uses the same reorder semantics
- **WHEN** the user drags a supported block grip to a valid before or after target
- **THEN** the same canonical source result is produced as the corresponding button moves
- **AND** drag movement before drop does not mutate source or document version

#### Scenario: Drag grip is flow-neutral
- **WHEN** an eligible block becomes hovered, focused, or actively dragged
- **THEN** its grip appears in the leading interaction area without shifting or narrowing the block content
- **AND** hiding the grip restores no layout because the content geometry never changed

#### Scenario: Parent list item moves with descendants
- **WHEN** a list parent with nested items or nested code is moved
- **THEN** its complete subtree moves without leaving descendants behind or changing their internal indentation

#### Scenario: Unsafe reorder is unavailable
- **WHEN** the target lacks a complete exact source unit, is inside the moving subtree, or is stale
- **THEN** reorder controls are disabled or the drop is ignored
- **AND** source mode remains the lossless fallback

### Requirement: Visual Edit renders HTML images
Visual Edit SHALL present raw-HTML images the same way Read mode does wherever Read mode renders them, and SHALL NOT collapse prose blocks into raw-source islands solely because they contain image tags. Standalone raw-HTML blocks containing `<img>` SHALL render through the shared HTML-parts pipeline (text, images, tables), honoring authored width and height, with a collapsible source payload when focused rather than a whole-block source island. Inline `<img>` tags inside paragraphs, headings, list items, blockquote leaves, and footnote text SHALL render as inline image atoms loaded through the same image pipeline as preview (workspace-relative paths, remote URLs, and data URIs), while the surrounding prose remains rendered and editable. Nested HTML-only regions inside lists and quotes SHALL render as HTML blocks through that same pipeline. Each inline image atom SHALL be source-backed: entering its byte-exact authored `<img>` tag range with the caret or a selection endpoint SHALL reveal the complete authored tag as one editable source run, and leaving the range SHALL restore the rendered atom without changing the document version. Prose blocks whose only inline HTML consists of complete `<img>` tags SHALL NOT use a whole-block HTML source island. When a prose block mixes `<img>` tags with other inline HTML, the image atoms SHALL still render and the non-image inline HTML SHALL appear as rendered supported tags or inert source fragments in the same mixed layout. Images inside HTML `<td>`/`<th>` cells SHALL render as images. Images inside GFM pipe-table cells SHALL present the flattened alt/URL text exactly as Read mode does.

#### Scenario: Standalone HTML image block renders
- **WHEN** an unfocused Visual Edit document contains a raw-HTML block such as `<p align="center"><img src="logo.svg" alt="Logo"></p>`
- **THEN** the block renders through the shared HTML-parts pipeline showing the image and honoring centering
- **AND** focusing the block keeps that rendered image visible and offers a collapsible exact HTML source payload

#### Scenario: Inline HTML image renders inside prose
- **WHEN** an unfocused Visual Edit paragraph, heading, list item, or blockquote line contains text and one or more complete `<img>` tags
- **THEN** each tag renders as an inline image atom between the surrounding rendered prose runs
- **AND** the block does not present a whole-block raw-source island

#### Scenario: Focused inline image reveals its exact source
- **WHEN** the caret or a selection endpoint enters the authored `<img …>` source range of an inline image atom
- **THEN** the complete byte-exact tag is revealed as one editable source run
- **AND** moving the caret out restores the rendered atom without a document-version change

#### Scenario: Mixed inline HTML renders images beside conservative source fragments
- **WHEN** a prose block mixes one or more `<img>` tags with other inline HTML such as `<a href=…>` wrappers, `<br>`, or `<em>…</em>`
- **THEN** the block renders each image atom in the mixed layout
- **AND** supported non-image inline HTML renders and unknown tags appear as byte-exact fragments alongside the atoms
- **AND** the block does not collapse into a whole-block source island

#### Scenario: Other inline HTML keeps the conservative fallback
- **WHEN** a prose block contains supported inline HTML but no `<img>` tag (for example only `<br>` or `<em>…</em>`)
- **THEN** the block renders that HTML with hidden tags
- **AND** no partial rendering mutates or misrepresents the authored source

#### Scenario: HTML image in a table cell matches Read mode
- **WHEN** a GFM table cell contains a complete `<img>` tag and the table contains no other inline HTML
- **THEN** the table renders with the cell showing the flattened alt/URL text as Read mode does
- **AND** the table does not collapse into a whole-table source island

#### Scenario: Inline HTML images share the preview image lifecycle
- **WHEN** an inline HTML image is visible in Visual Edit
- **THEN** its URL is claimed, preloaded, and evicted through the same preview image cache lifecycle as block-level images
- **AND** pending and failed loads present the same placeholders as Read mode

### Requirement: Document-ordered block stream for list-nested blocks

When a list item contains nested block constructs (fenced code blocks, tables, blockquotes, HTML blocks), the parsed preview block stream SHALL present the list item and each nested block as separate blocks in document (source) order: the list item's opening text precedes its nested blocks. Paragraphs after or between fenced code blocks SHALL appear once at the owning list's content column in Read, Split Preview and Visual Edit, with their inline formatting and no additional marker. A list item block's source range SHALL NOT swallow the source range of a nested block that is also emitted as its own block; consumers that assume monotonically ordered, disjoint block source ranges SHALL NOT encounter an overlap from this pattern. Each nested block emitted while list containers are open SHALL record how many list levels enclose it (0 when not inside any list), so renderers can place it inside its owning list.

#### Scenario: List item with trailing nested fenced code block

- **WHEN** a list item's text is followed by a fenced code block indented to nest inside that same item
- **THEN** the parsed block stream contains the list item block before the code block
- **AND** the list item's source range ends no later than the nested code block's source range start
- **AND** the code block records a list nesting depth of 1

#### Scenario: Multiple list items each with nested code

- **WHEN** several sibling list items each contain a nested fenced code block
- **THEN** the block stream alternates item, code block, item, code block in source order
- **AND** reading mode renders each code block below the bullet it belongs to, indented to that item's content column

#### Scenario: Indented code block inside a nested ordered list

- **WHEN** a nested ordered list item's marker is followed by five or more spaces, so CommonMark parses the item's content as an indented code block (e.g. `2. Item 2` followed by `    1.     Sub item 1` and `    2. sub item 2`)
- **THEN** the block stream contains the outer item, the empty nested item, the indented code block recording a list nesting depth of 2, and the following nested item, in source order
- **AND** reading mode renders the code block indented to the nested item's content column, between the nested items it belongs to

#### Scenario: List items without nested blocks are unaffected

- **WHEN** a list contains only plain or inline-formatted items
- **THEN** block variants, content, ordering, and source ranges are unchanged from CommonMark event order

#### Scenario: Instructions between two fenced examples

- **WHEN** an ordered list item contains a command, an explanation with inline code, a configuration fence and a final instruction with strong emphasis
- **THEN** the opening text, command, explanation, configuration and final instruction appear in authored order with distinct source ranges
- **AND** the next sibling retains its own number

### Requirement: Visual Edit list items with nested fenced code blocks

In Visual Edit mode, a list item containing a nested fenced code block SHALL render the item's opening text as one normal, directly editable list row and the nested code block as one source-backed code editor row, in source order. The nested code editor row SHALL be indented to the owning list item's content column (the same inset the item's own content sits at, one marker column past the item's indent step), so the code block stays visually inside its list. Neither the item text nor the code content SHALL appear twice on screen, and neither SHALL fall back to a conservative raw-source box solely because of the nesting structure.

#### Scenario: Nested fence renders item row plus code editor row

- **WHEN** Visual Edit displays a list item whose indented continuation contains a fenced code block
- **THEN** the item's bullet and inline content render as a normal editable list row
- **AND** the fenced code block renders below it as the code editor row used for top-level fences, indented to the item's content column
- **AND** no raw `- `, link syntax, or literal fence markers are shown for either row

#### Scenario: Indented code block nested two list levels deep

- **WHEN** Visual Edit displays a nested list whose item content is an indented code block (marker followed by five or more spaces)
- **THEN** the nested item's marker renders as a list row at its list level
- **AND** the indented code block renders as the code editor row indented to that nested item's content column
- **AND** editing the code payload remains source-backed with unchanged caret mapping

#### Scenario: No duplicated content

- **WHEN** Visual Edit displays the document region spanning such a list item and its nested code block
- **THEN** every source byte of the region is owned by exactly one visual row
- **AND** no row is force-marked as an unsupported source island due to range overlap

#### Scenario: Editing either row stays source-backed

- **WHEN** the user edits the item text row or the nested code payload in Visual Edit
- **THEN** the edit applies to the canonical Markdown source through the existing mutation paths
- **AND** the other row's rendered content remains intact

#### Scenario: Editable continuation after a command

- **WHEN** prose follows a fence within a tight or loose list item
- **THEN** the prose has its own editable paragraph row with the original source mapping and list depth
- **AND** an unfocused row displays strong emphasis and inline code without raw delimiters or an unsupported source box

### Requirement: Visual Edit mixed-prose line breaks
When Visual Edit lays out a prose row as mixed fragments (because the row contains a link or footnote navigation icon, an inline math atom, or an inline HTML image), authored soft breaks and hard breaks inside that row SHALL still start a new visual line, matching Read and Split Preview for the same source. Intra-line wrapping of long prose, progressive syntax reveal, and source-backed editing SHALL remain unchanged. Interaction-only layout grouping SHALL NOT change document version or invalidate per-version derived caches.

#### Scenario: Consecutive source lines with a link stay stacked
- **WHEN** a paragraph (or heading / list item / quoted leaf) is written as consecutive source lines with no blank separator, at least one of those lines contains a Markdown link, and Visual Edit is active
- **THEN** each authored line renders on its own visual row rather than joining into a single line
- **AND** the link keeps its rendered label on the line that owns the link

#### Scenario: Hard breaks still break in mixed layout
- **WHEN** a mixed-fragment prose row contains a Markdown hard break (two trailing spaces or a backslash before the newline)
- **THEN** the text after that break renders on the following visual row

#### Scenario: Single-line mixed prose is unchanged
- **WHEN** a mixed-fragment prose row contains no authored line break
- **THEN** its fragments continue to wrap as one flowing paragraph
- **AND** inline atoms stay on that same flow

### Requirement: WYSIWYG coverage roadmap
The repository SHALL maintain, as part of the Visual Edit WYSIWYG coverage matrix, a prioritized roadmap of every Markdown construct that is currently classified as a WYSIWYG coverage gap. The roadmap SHALL name, for each gap, the construct, its current rendering (transitional source view), its target WYSIWYG class (rendered or progressive-reveal), its priority, its rough implementation effort, and the implementation seam in the existing code. The roadmap SHALL be closed incrementally by future changes, each of which SHALL move one or more constructs out of the gap class and update this roadmap. After this change the remaining primary gap SHALL be multiline or otherwise unprovable images. The roadmap SHALL also track residual unsupported gap bytes as a secondary gap. YAML front matter, reference-style block images, ragged tables, math Pending/Error states, indented code blocks, unclosed or malformed fenced code, and definition lists SHALL NOT remain on the roadmap. Task-list checkbox click interaction SHALL NOT remain on the roadmap once Visual Edit checkboxes are clickable.

#### Scenario: Primary gaps are tracked with priority and effort
- **WHEN** a contributor reads the WYSIWYG coverage roadmap
- **THEN** the current primary gap (multiline or otherwise unprovable images) is listed with priority, effort, target class, and implementation seam
- **AND** YAML front matter, reference-style block images, ragged tables, math render-failure states, indented code blocks, and unclosed or malformed fenced code are absent from the open-gap list

#### Scenario: Closing a gap updates the roadmap
- **WHEN** a future change implements WYSIWYG rendering for a construct that the roadmap tracks as a gap
- **THEN** that change's spec delta moves the construct out of the gap class in the `Maintained Visual Edit support classification` matrix and removes it from this roadmap
- **AND** the change's proposal cites this roadmap requirement as its motivation

#### Scenario: Closed gaps do not regress
- **WHEN** a construct previously tracked as a gap has been implemented as rendered or progressive-reveal WYSIWYG (for example definition lists, indented code blocks, unclosed or malformed fenced code, YAML front matter, reference-style block images, empty ATX headings and empty list items, decoded HTML entities in the proven set, angle-bracket autolinks, ragged tables, math Pending/Error payload editors, escaped punctuation, the supported inline-HTML subset, standalone HTML blocks, reference-style links, inline-dollar math, footnote and link-reference definitions, heading attributes, GFM alerts, or Visual Edit task-list checkbox click)
- **THEN** the coverage matrix classifies the construct in its implemented class and the construct does not reappear on the roadmap

#### Scenario: Secondary gaps are visible but lower priority
- **WHEN** a contributor evaluates whether to pick up a secondary gap (for example residual unsupported gap bytes)
- **THEN** the roadmap lists the secondary gap with its effort and implementation seam
- **AND** the contributor can open a change that closes it without re-litigating whether it is a gap

#### Scenario: New gaps discovered in implementation are added to the roadmap
- **WHEN** implementation or testing reveals a Markdown construct that renders as raw source in Visual Edit and is not yet on the roadmap
- **THEN** the discovering change SHALL add the construct to this roadmap with its class, priority, effort, and seam before completing
- **AND** the change SHALL NOT close the gap in the same change unless the gap is trivial

#### Scenario: Task-list checkbox click is a closed gap
- **WHEN** a contributor reads the WYSIWYG coverage roadmap after this change
- **THEN** task-list checkbox click is absent from the open-gap list
- **AND** the coverage matrix records clickable Visual Edit task checkboxes as rendered WYSIWYG

### Requirement: GFM table preview blocks carry parser event source ranges

The parser SHALL assign each `PreviewBlock::Table` the source range of the pulldown-cmark table event that produced that block’s rows. The range SHALL be non-empty and SHALL cover the authored GFM table bytes. The parser SHALL NOT assign an empty `0..0` placeholder range, and SHALL NOT zip table cell content to source ranges produced by a separate document scan that can skip tables the CommonMark+GFM parser emits. After derivation, GFM tables SHALL appear in the preview block stream in document (source) order. Nested-in-list table ordering MAY still be restored by sorting blocks on those event source-range starts. That sort SHALL NOT be used to repair invented placeholder ranges. Editing lookup SHALL resolve against the parser-owned table span. Cell mapping, caret-based column selection, and table replacements SHALL agree on the authored GFM delimiters.

When an HTML comment whose payload is exactly a Markion column-width comment (`<!-- markion-cols:… -->`) immediately precedes a GFM table at the same block nesting, derivation SHALL extend that table’s source range to include the comment and SHALL NOT emit the comment as a separate Html preview block. Cell-editing lookup SHALL continue to use the pipe-table slice inside that range.

#### Scenario: One-column GFM tables keep their event ranges

- **WHEN** the document contains a one-column GFM table (`| header |\n| --- |` with or without body rows) that the CommonMark+GFM parser emits as a table
- **THEN** the corresponding preview table block’s source range is non-empty
- **AND** the source slice for that range contains the table’s header line at its authored offset

#### Scenario: Mixed one-column and multi-column tables stay in document order

- **WHEN** a document has ordinary multi-column GFM tables, then one or more one-column `| command |\n| --- |` tables, then later multi-column result tables
- **THEN** the preview block stream lists those tables in authored source order
- **AND** no result-table block is placed at source offset `0` unless that table is actually authored at the start of the document
- **AND** no table block is inserted between an H2 and the immediately following H3 when the source between them is only blank lines

#### Scenario: Empty placeholder ranges are not used for tables

- **WHEN** the parser emits a GFM table with at least one row
- **THEN** that table’s preview `source_range` is non-empty
- **AND** `source_range.start` equals the start of the pulldown-cmark table event for that table (adjusted for any front-matter body offset), or the start of an absorbed immediately-preceding column-width comment

#### Scenario: Nested list tables still follow document order

- **WHEN** a list item contains a nested GFM table
- **THEN** the preview stream places the list item block before that table
- **AND** the list item’s source range ends no later than the nested table’s source range start

#### Scenario: Column-width comments are absorbed into the following table

- **WHEN** the document contains `<!-- markion-cols:30,70 -->` immediately followed by a two-column GFM table
- **THEN** preview derivation emits one Table block whose source range includes the comment and the table
- **AND** no Html preview block is emitted for that comment

#### Scenario: Table formatting preserves adjacent prose

- **WHEN** Format Table acts on a GFM table that immediately follows a separate paragraph containing a pipe
- **THEN** only the parser-owned table bytes can change
- **AND** the authored header, neighboring paragraph, and their ordering are preserved

#### Scenario: An escaped pipe stays in its authored cell

- **WHEN** a GFM cell contains a pipe escaped by one or more consecutive backslashes
- **THEN** direct editing and caret-based column selection locate the same cells that the table displays
- **AND** Format Table preserves the authored escape bytes, alignment, and logical columns

### Requirement: CRLF HTML events coalesce into one preview block

When pulldown-cmark emits consecutive `Event::Html` pieces whose source ranges are separated only by whitespace that is not a CommonMark blank line (including a lone CR left after CRLF normalization), the parser SHALL emit a single `PreviewBlock::Html`. That block’s `source_range` SHALL be the contiguous span from the first piece through the last, and its `html` string SHALL be the corresponding slice of canonical document text (not a concatenation of event payloads that omit CR). Two HTML blocks separated by a blank line SHALL remain two preview blocks. The same coalescing SHALL apply to HTML accumulated into list items and blockquotes. Incremental source-mapped derivation SHALL match this full-parse result.

#### Scenario: CRLF table lines become one HTML preview block

- **WHEN** the document contains a multi-line raw HTML `<table>…</table>` whose line endings are CRLF and which contains no blank line between tags
- **THEN** `preview_blocks()` contains exactly one `PreviewBlock::Html` for that table
- **AND** that block’s `source_range` covers the authored `<table` through `</table>`
- **AND** the block’s `html` matches the document slice for that range

#### Scenario: LF table lines stay one HTML preview block

- **WHEN** the same table markup uses LF line endings
- **THEN** `preview_blocks()` still contains exactly one `PreviewBlock::Html` for that table

#### Scenario: Blank line keeps two HTML blocks apart

- **WHEN** the document contains two complete raw HTML blocks separated by a blank line (for example two `<p>…</p>` blocks)
- **THEN** `preview_blocks()` contains two `PreviewBlock::Html` entries in document order

### Requirement: Visual Edit double-click word selection
When Visual Edit is active, a double click of the primary pointer button on rendered editable text SHALL select the maximal contiguous run of same-class characters surrounding the clicked position in the displayed text, replacing the caret with that selection so immediate follow-up editing (formatting, replacement, copy) applies to the run. Character classes SHALL be word characters (letters and digits, including CJK ideographs and kana), punctuation, and whitespace, so a double click selects the word, the contiguous CJK run between whitespace or punctuation, or the punctuation/whitespace run respectively. The selection SHALL be the canonical contiguous source range whose rendered projection is that displayed run: hidden Markdown syntax at the selection edges SHALL be excluded, hidden syntax inside the run SHALL remain within the selection, and boundaries SHALL resolve to valid UTF-8 character boundaries. A double click on a rendered inline atom (such as inline math or an inline image) SHALL select the atom's authored source range. If no non-empty source range resolves for the clicked run, the editor SHALL fall back to the existing single-click caret placement. A pointer click with the Shift modifier held SHALL keep the existing extend-selection behavior regardless of click count, and a drag that continues after a double-click word selection SHALL extend the selection under the existing drag-selection rules. Double-click word selection is pointer-only interaction: it SHALL NOT change document text, the document version, the dirty flag, the undo/redo history, or any derived Markdown cache, and an in-viewport double click SHALL follow the existing viewport-preservation rules for pointer placement.

#### Scenario: Double-click selects the word at the pointer
- **WHEN** the user double-clicks inside an English word in a rendered Visual Edit paragraph
- **THEN** the whole word is selected, from its first to its last character
- **AND** the selection is ready for immediate formatting, replacement, or copy

#### Scenario: Double-click selects a contiguous CJK run
- **WHEN** rendered Visual Edit text contains a Chinese phrase surrounded by whitespace or punctuation and the user double-clicks any character of the phrase
- **THEN** the contiguous run of CJK characters is selected up to the surrounding whitespace or punctuation

#### Scenario: Double-click on punctuation or whitespace selects that run
- **WHEN** the user double-clicks a punctuation character or a whitespace sequence in rendered Visual Edit text
- **THEN** the contiguous punctuation or whitespace run at that position is selected instead of a word

#### Scenario: Word selection excludes hidden syntax at its edges
- **WHEN** rendered bold text such as `**word**` displays as "word" and the user double-clicks it
- **THEN** the selection covers exactly the displayed word content and not the hidden emphasis markers at the edges
- **AND** typing over the selection replaces the word content while the emphasis formatting is preserved

#### Scenario: Word selection spans hidden syntax inside the run
- **WHEN** split emphasis such as `bo**ld**` displays as "bold" and the user double-clicks the displayed word
- **THEN** the selection is one contiguous source range covering both visible halves and the hidden markers between them

#### Scenario: Double-click on a rendered inline atom selects its source
- **WHEN** the user double-clicks a rendered inline atom such as inline math or an inline image in Visual Edit
- **THEN** the atom's authored source range is selected

#### Scenario: Modifier and follow-up pointer behavior is unchanged
- **WHEN** the user Shift-clicks, single-clicks, or drag-selects Visual Edit text, including with repeated clicks
- **THEN** the existing placement, extend-selection, and drag-selection behaviors apply unchanged

#### Scenario: Double-click selection does not mutate document state
- **WHEN** the user double-clicks rendered Visual Edit text that is fully inside the viewport
- **THEN** the document text, version, dirty flag, undo/redo history, and derived Markdown caches remain unchanged
- **AND** the viewport does not move

### Requirement: Markdown AST serialization preserves list-item block structure
`render_to_markdown` SHALL serialize a list item's child blocks (`ListItem.blocks`) with the blank-line separation CommonMark requires, so that parsing the rendered output reproduces the item's block structure: a child paragraph or other child block SHALL re-parse as a separate child block of the same item rather than merging into the item's inline content as a lazy continuation. Sibling child blocks of one item SHALL likewise be separated so they do not merge with each other. Tight items (inline content only, or inline content followed by nested sub-items) SHALL render as compactly as before, with no added blank lines.

#### Scenario: Loose list item survives round-trip
- **WHEN** a document contains a list item with a second paragraph (e.g. source `- first paragraph\n\n  second paragraph\n`)
- **THEN** rendering the parsed document and re-parsing the output yields a list item that still contains the second paragraph as a separate child block
- **AND** the item's inline content is unchanged

#### Scenario: Sibling child blocks stay separate
- **WHEN** a list item contains more than one child block (e.g. two paragraphs, or a paragraph followed by a fenced code block)
- **THEN** rendering and re-parsing preserves each child block as a distinct block of the item

#### Scenario: Tight items render compactly
- **WHEN** a list item has only inline content, or inline content followed by nested sub-items
- **THEN** the rendered output contains no blank lines inside the item and matches the previous compact rendering

#### Scenario: Export input preserves loose list items
- **WHEN** a document with a multi-paragraph list item is exported through the pandoc-backed path
- **THEN** the Markdown handed to pandoc keeps the list item's paragraph structure intact

### Requirement: Visual Edit renders unquoted list trailing blank lines as unindented whitespace rows
When an unquoted list item is followed by authored blank lines (at document end, before following content, or between loose-list items), Visual Edit SHALL present those blank lines as full-width `Whitespace` rows at the document's left margin — the same presentation blank lines already use between paragraphs and after quoted lists — instead of painting them inside the indented list-item row. The single newline that only separates the item from the next block SHALL occupy paragraph spacing and MUST NOT add a body-height blank line. Each further blank line SHALL occupy one body paragraph line. Each of those newlines SHALL keep its own source-backed, individually addressable position, and a caret on any of those rows SHALL paint at the row's left edge, aligned with the first content column of the surrounding document flow rather than with the list item's marker or text column. The caret at end-of-file after such a list SHALL keep its own empty insertion row when the last list line ends with a newline, and that empty row SHALL NOT add a body-height blank line.

#### Scenario: Caret on a blank line below a nested list sits at the left margin
- **WHEN** the document contains a nested list whose innermost item is followed by several blank lines and the user places the caret on any of those blank lines
- **THEN** the caret is painted at the blank row's left edge, not indented to the inner list level nor aligned with the item's text column
- **AND** clicking the row, typing, and Undo keep using that line's canonical source offset

#### Scenario: Loose-list separators and mid-document tails use the same geometry
- **WHEN** a single blank line separates two items of a loose list or follows a list before subsequent content
- **THEN** that newline renders as an unindented whitespace row that occupies paragraph spacing and does not add a body-height blank line
- **AND** the row is not duplicated before the next block
- **AND** each blank line beyond that separator occupies one body paragraph line

### Requirement: Revealed list structural prefixes align with the unfocused marker edge
While a list row's structural prefix is revealed for editing (caret on the marker, its following spaces, or an empty item), Visual Edit SHALL start the row's revealed source text at the same left edge the marker glyph occupies while the row is unfocused, instead of reserving the marker column width and shifting the revealed text to the right. The unfocused marker presentation (bullet, number, or task checkbox in the marker column) SHALL remain unchanged, and hiding the marker column SHALL NOT affect task-checkbox hit targets, which exist only while the prefix is hidden.

#### Scenario: Caret on a top-level bullet marker
- **WHEN** the caret sits on the `-` marker or the space following it in a top-level list row
- **THEN** the revealed `-` is painted at essentially the same left edge where the bullet glyph renders while the row is unfocused, without the reserved marker-column offset

#### Scenario: Empty and nested items keep working text flow
- **WHEN** an empty list item (`- ` with no content) or a nested item has its prefix revealed
- **THEN** the revealed source text still flows from the row's left edge, and pointer placement, text input, and IME caret geometry follow the same painted positions

### Requirement: Visual Edit renders content-free HTML markers as compact rows
A content-free HTML marker — an HTML-only paragraph or block whose tags carry no visible text and which contains no skipped script or style raw-text body (for example a bookmark anchor `<a id="english"></a>` or an empty container) — SHALL be owned by the HTML block path rather than dropped into an unsupported source island, and Visual Edit SHALL present it as a single compact source line styled as muted monospace text WITHOUT the source-island chrome (border, background, padding) or block margins that content-bearing HTML blocks use. Authored `<br>` line breaks count as visible content — a run of only breaks keeps the ordinary paragraph path that paints their empty lines. The compact row SHALL remain fully editable: pointer placement, caret painting, IME composition, and text input SHALL work through the same payload-field source projection, and adding visible content SHALL restore the ordinary presentation (styled paragraph for inline HTML with text, bordered HTML presentation for blocks) on the next parse. Authored blank lines around the marker SHALL keep their ordinary whitespace-row presentation.

#### Scenario: Bookmark anchor above a heading
- **WHEN** the document contains `<a id="english"></a>` followed by a blank line and a heading, and the caret is placed on the marker row or elsewhere
- **THEN** the marker occupies one slim source line with no extra vertical whitespace beyond that line and the authored blank lines
- **AND** placing the caret in the row, typing, and undo operate on the anchor's canonical source bytes

#### Scenario: Content-bearing HTML keeps its presentation
- **WHEN** the same position holds HTML with visible content — text inside style tags (`<b>bold</b>`), a labeled link anchor, or a block that flattens to text, an image, or a table
- **THEN** it keeps its existing presentation: inline-styled prose for HTML with text, and the bordered HTML block layout otherwise

### Requirement: In-document table of contents from a TOC token
The editor SHALL treat a standalone paragraph whose trimmed plaintext is exactly `[TOC]` (ASCII, case-insensitive) as an in-document table of contents. The canonical source SHALL remain that token. Read mode, Split Preview, and unfocused Visual Edit SHALL render the current document outline as a nested, clickable heading list. Activating a TOC entry SHALL navigate to that heading the same way the outline panel does, without mutating document text, dirty state, undo history, or document version. When the Visual Edit caret belongs to the TOC block, the editor SHALL reveal the authored `[TOC]` token so the user can edit or delete it. A `[TOC]` token inside a list item, fenced code, or other non-paragraph construct SHALL remain ordinary text. Missing headings SHALL render an empty TOC without inventing source.

#### Scenario: TOC token renders a live outline
- **WHEN** the document contains a paragraph that is only `[TOC]` or `[toc]` and the document has headings
- **THEN** Read, Split Preview, and unfocused Visual Edit show those headings as a nested clickable list
- **AND** the canonical source still contains the `[TOC]` token rather than an expanded Markdown list

#### Scenario: Clicking a TOC entry jumps without mutating
- **WHEN** the user activates a TOC heading entry
- **THEN** the editor navigates to that heading’s source position and brings it into view for the active mode
- **AND** document text, version, dirty state, and undo history are unchanged

#### Scenario: Focused Visual Edit TOC reveals the token
- **WHEN** the Visual Edit caret belongs to the TOC block
- **THEN** the authored `[TOC]` token is visible for editing
- **AND** deleting that block removes the token through the existing exact block-delete path

#### Scenario: List-item TOC text is not a widget
- **WHEN** a list item’s text is `[TOC]`
- **THEN** Visual Edit and preview keep it as list-item text
- **AND** they do not replace the item with a generated outline

### Requirement: Footnote reference hover preview
The editor SHALL show a presentation-only tooltip with the matching footnote definition text when the pointer hovers a resolved footnote reference in Read, Split Preview, or Visual Edit. Hovering SHALL NOT mutate document text, dirty state, undo history, or document version. Unresolved footnote labels SHALL omit the tooltip. In Visual Edit, holding the platform secondary modifier and clicking the footnote label SHALL jump to the definition.

#### Scenario: Hovering a resolved footnote shows its definition
- **WHEN** the document defines `[^note]` and the pointer hovers a `[^note]` reference in Read, Split Preview, or Visual Edit
- **THEN** a tooltip shows that definition’s text
- **AND** document version and derived caches are unchanged

#### Scenario: Unresolved footnote markers have no tooltip
- **WHEN** the pointer hovers a footnote-like marker whose label has no definition
- **THEN** the editor does not show a footnote tooltip

### Requirement: In-document heading anchor navigation
The editor SHALL resolve bare Markdown link destinations of the form `#fragment` to a document heading. A successful match SHALL jump to that heading the same way the outline panel does, without calling the platform URL opener and without mutating source. Visual Edit SHALL attach a heading navigation target to such links when the heading exists, and SHALL NOT paint a separate open icon for it. Links that are not a bare `#fragment`, or whose fragment matches no heading, SHALL keep existing URL-open behavior. Heading ids SHALL prefer an authored heading attribute `{#id}` when present; otherwise they SHALL slugify the heading title keeping Unicode letters and digits, and duplicate ids SHALL uniquify with a numeric suffix (`hello`, then `hello-1`).

#### Scenario: Hash link jumps to the heading
- **WHEN** the document contains `## Hello` and a link `[go](#hello)`
- **THEN** activating that link in Read, Split Preview, or Visual Edit navigates to the Hello heading
- **AND** the platform URL opener is not invoked
- **AND** document text and version are unchanged

#### Scenario: Authored heading id wins
- **WHEN** the document contains `## Hello {#custom}` and a link `[go](#custom)`
- **THEN** activating that link jumps to that heading

#### Scenario: Duplicate titles uniquify
- **WHEN** the document contains two headings titled `Hello`
- **THEN** the first heading’s id is `hello` and the second is `hello-1`
- **AND** `[go](#hello-1)` jumps to the second heading

#### Scenario: CJK titles remain jumpable
- **WHEN** the document contains `## 中文标题` and a link `[go](#中文标题)`
- **THEN** activating that link jumps to that heading

### Requirement: Shared inline HTML semantics across rendered contexts

Read, Split Preview and Visual Edit SHALL consistently render supported inline HTML in Markdown paragraphs, headings, lists, blockquotes and GFM cells, and in standalone HTML content. Supported elements SHALL include strong/b, em/i, s/del/strike, u/ins, code/kbd/samp, mark, sub/sup, neutral span, colored span/font, and a anchors. Supported inert attributes SHALL not expose tags or discard the element's styling. Nested styles and links SHALL restore their enclosing state when closed. Escaped or entity-decoded tag text SHALL remain literal.

#### Scenario: Mixed prose retains colored linked formatting

- **WHEN** prose contains a colored span with bold content and an HTML anchor
- **THEN** all rendered modes retain the color, bold style and decoded destination with hidden tag syntax
- **AND** following text restores its previous style and link

#### Scenario: Visual HTML remains exactly editable

- **WHEN** the caret enters supported HTML, including an anchor wrapping an image
- **THEN** Visual Edit reveals its exact safe containing source group and preserves UTF-8 mapping
- **AND** edits use the existing mutation and undo paths without rewriting unrelated markup

#### Scenario: Harmless wrappers and aliases stay rendered

- **WHEN** text uses span wrappers, title/class/id metadata or kbd/samp tags
- **THEN** neutral wrappers preserve content and code-like aliases use the code style
- **AND** malformed or unsupported forms retain source-backed fallback

### Requirement: Explicit inline HTML breaks are preserved

Every authored br element SHALL contribute one rendered line break in mixed Markdown and shared HTML rendering, including consecutive, leading and trailing breaks. Structural HTML boundaries SHALL not accidentally merge or multiply explicit breaks.

#### Scenario: Repeated and edge breaks survive

- **WHEN** content contains br elements at its beginning, end or consecutively in the middle
- **THEN** each explicit break occupies its corresponding line transition in every rendered mode
- **AND** Visual Edit retains the exact tag source mapping

### Requirement: Markdown delimiter auto-pair on editing surfaces
When Markdown auto-pair is enabled, typing an opening delimiter on the source editor, Visual Edit prose, or a Visual Edit table cell SHALL insert the matching closer and leave the caret between the pair; typing an opener over a non-empty selection SHALL wrap that selection; typing a closer whose next source character is already that closer SHALL move the caret past it without inserting; Backspace between an empty pair SHALL delete both characters. The paired openers SHALL be `*`, `_`, `` ` ``, `$`, `(`, `[`, `{`, `"`, and `'`. Pairing SHALL NOT run while an IME marked range is active, when the previous character is a backslash, or inside a fenced-code, block-math, or diagram payload editor. Pairing SHALL be one canonical source mutation through the existing dirty-state, undo/redo, autosave, and recovery path.

#### Scenario: Typing an opener inserts a wrap pair
- **WHEN** Markdown auto-pair is enabled and the user types `*` with an empty selection in Visual Edit prose or the source editor
- **THEN** the source contains `**` at that offset with the caret between the two characters
- **AND** one Undo removes both characters

#### Scenario: A selection is wrapped
- **WHEN** Markdown auto-pair is enabled and the user types `(` over a non-empty, exactly mapped selection
- **THEN** the selected text is wrapped in `(` and `)`
- **AND** the resulting selection stays on the wrapped content

#### Scenario: Typing the closer skips an existing pair
- **WHEN** the source after the caret is already the matching closer for the character just typed
- **THEN** the editor moves the caret past that closer
- **AND** it does not insert a second closer or bump derived caches beyond the caret move

#### Scenario: Backspace unwraps an empty pair
- **WHEN** the caret sits between a just-inserted empty pair and the user presses Backspace
- **THEN** both the opener and closer are removed in one edit

#### Scenario: Pairing is suppressed in code and during IME
- **WHEN** the caret is inside a fenced-code, block-math, or diagram payload editor, or an IME composition is active
- **THEN** typed `*` / `` ` `` / `$` insert only the typed character

#### Scenario: Disabled preference types literally
- **WHEN** Markdown auto-pair is off
- **THEN** typing an opener inserts only that opener

### Requirement: Unfocused Visual Edit block markers stay hidden after Enter
When the Visual Edit caret leaves a heading, ordered or unordered list item, task-list item, or blockquote row — including by pressing Enter to start the next paragraph or list item — that row SHALL hide its structural Markdown prefixes (`#`–`######`, list/task markers, `>`) and present the rendered form (heading typography, list/task glyph, quote bar). Hiding prefixes SHALL NOT rewrite `MarkdownDocument.text`. A line whose source is a just-typed ATX, list, task, or quote prefix (with optional heading title text) SHALL be classified as that block on the next derivation so the unfocused row does not keep the marker characters as visible prose. Focusing the row SHALL still reveal the prefix through the existing progressive-reveal mapping.

#### Scenario: Enter after a heading hides the hashes
- **WHEN** the Visual Edit caret is in an ATX heading and the user presses Enter, producing a following paragraph
- **THEN** the heading row paints without visible `#` markers
- **AND** the heading source still contains those hashes
- **AND** moving the caret back onto the heading reveals the prefix

#### Scenario: Enter after a list item hides the previous marker source
- **WHEN** the caret is in a non-empty list or task item and the user presses Enter to continue the list
- **THEN** the previous item shows the rendered bullet, number, or checkbox glyph rather than `- ` / `1. ` / `- [ ]`
- **AND** the new item may reveal its prefix while it owns the caret

#### Scenario: Typed heading prefix becomes a heading, not leftover prose
- **WHEN** the user types `## Title` at the start of a Visual Edit paragraph and presses Enter
- **THEN** the previous row is a heading whose unfocused presentation hides `##`
- **AND** the following row is a paragraph

#### Scenario: Caret leave without Enter also hides prefixes
- **WHEN** the user clicks another Visual Edit row so a heading or list row no longer owns the caret
- **THEN** that row hides its structural prefixes
- **AND** document version, dirty state, and derived Markdown caches are unchanged

### Requirement: Visual Edit task-list checkboxes are clickable
In Visual Edit, an unfocused (prefix-hidden) task-list item SHALL present its checkbox glyph as a pointer target. Activating that glyph SHALL toggle the item's canonical task marker between `[ ]` and `[x]` as one exact source mutation, preserving the item text, list indentation, and surrounding source. `[X]` SHALL toggle off to `[ ]`. The click SHALL NOT run when the task prefix is revealed as source, SHALL NOT edit Read or Split Preview, and SHALL NOT bump document version if the pointer misses the glyph. Showing the glyph and hovering it SHALL NOT mutate the document.

#### Scenario: Clicking an unchecked box checks it
- **WHEN** a Visual Edit task item is unchecked and its checkbox glyph is visible
- **AND** the user primary-clicks that glyph
- **THEN** the source marker at that item becomes `[x]`
- **AND** one Undo restores `[ ]`

#### Scenario: Clicking a checked box unchecks it
- **WHEN** a Visual Edit task item is checked (`[x]` or `[X]`) and the user primary-clicks its checkbox glyph
- **THEN** the source marker becomes `[ ]`

#### Scenario: Revealed source marker is not a toggle hit target
- **WHEN** the caret is in a task item so `- [ ]` / `- [x]` is revealed
- **THEN** clicking inside the revealed prefix edits or places the caret in source
- **AND** it does not perform a separate checkbox-toggle mutation

#### Scenario: Read and Split Preview stay inert
- **WHEN** the user clicks a task-list checkbox glyph in Read mode or Split Preview
- **THEN** the document text, dirty state, and undo history are unchanged

### Requirement: Colon emoji shortcode completion
When the user types `:` at a word boundary (start of line, whitespace, or opening punctuation) on the source editor or Visual Edit prose, outside fenced-code / math / diagram payloads and outside an IME composition, the editor SHALL open a localized shortcode palette filtered by the ASCII prefix after that colon against the maintained emoji shortcode table. Confirming a row (Enter, Tab, or pointer) SHALL replace the open `:query` with the canonical `:name:` (including the closing colon) as one undoable source edit; the preview and unfocused Visual Edit SHALL render the matching emoji glyph through the existing shortcode parser. Escape or moving the caret so the token is no longer an open shortcode SHALL dismiss the palette without writing. Opening, filtering, moving the highlight, and dismissing SHALL NOT increment document version. If a slash-command palette is already open for a `/` query, that palette SHALL take priority and this completer SHALL NOT open.

The palette SHALL appear beside the current caret with the same below-source offset, compact width, theme colors, border, rounding, shadow, padding, and button spacing as slash completion, adjusted to fit the viewport. Emoji candidates SHALL use compact glyph buttons with shortcode tooltips and an active-shortcode caption. Source-editor completion SHALL follow its own caret geometry rather than stale Visual Edit bounds.

The unfiltered emoji palette SHALL show six rows of six candidates (36 per visible window), increasing its overall height to approximately twice the initial two-row popup while retaining its width and button dimensions. Filtered results SHALL use only the rows needed for their matching candidates. Keyboard and pointer-wheel navigation SHALL advance through all matching results using the larger candidate window.

Recognized line-leading `:name:` tokens SHALL take precedence over definition-list markers, including consecutive emoji lines and mixed documents containing genuine definitions. Visual Edit, preview and HTML export SHALL show the same glyph without consuming the token's opening colon. A caret remaining at the confirmed token boundary or moving elsewhere within its block SHALL NOT reveal another emoji merely because it shares that block. Explicit caret entry into a token SHALL retain the configured progressive-inline reveal behavior. Completion SHALL support the existing Markdown library's broader emoji catalog as well as all legacy application aliases and glyph choices. Every filtered candidate SHALL be reachable while preserving the compact popup dimensions.

#### Scenario: Colon at a word boundary opens the palette
- **WHEN** the user types `:smi` in Visual Edit prose after a space
- **THEN** a palette lists shortcodes whose names start with `smi` (for example `smile`)
- **AND** document version is unchanged until a row is confirmed

#### Scenario: Confirm inserts the shortcode
- **WHEN** the palette is open on `smile` and the user confirms
- **THEN** the source at that token is `:smile:`
- **AND** unfocused Visual Edit and preview render the smile emoji
- **AND** one Undo restores the text from before the confirmation

#### Scenario: Escape dismisses without writing
- **WHEN** the emoji palette is open and the user presses Escape
- **THEN** the palette closes
- **AND** the authored `:query` remains as typed
- **AND** document version is unchanged by the dismiss

#### Scenario: Time and URLs do not open the palette
- **WHEN** the user types `12:30` or `https://example.com`
- **THEN** the emoji palette does not open

#### Scenario: Slash commands win on a slash query
- **WHEN** the slash-command palette is open because the line starts with `/`
- **THEN** typing `:` inside that query does not open the emoji palette

#### Scenario: Block-start emoji completion matches slash placement
- **WHEN** the user types `:` at a Visual Edit block start
- **THEN** the emoji palette opens beside the caret using slash completion's placement and compact styling
- **AND** all displayed candidate buttons remain inside the popup and usable viewport

#### Scenario: Shortcodes remain discoverable in the compact palette
- **WHEN** the user hovers a glyph or navigates results with the keyboard
- **THEN** the highlighted result and its shortcode caption agree
- **AND** the hovered glyph has a shortcode tooltip
- **AND** source, document version, undo history, and derived-cache identity are unchanged

#### Scenario: Source completion follows the source caret
- **WHEN** the user types an eligible colon query in the source editor, including after scrolling or switching from Visual Edit
- **THEN** the compact palette opens beside the source caret within the viewport
- **AND** confirmation and Undo preserve the existing shortcode replacement semantics

#### Scenario: Consecutive emoji lines retain their opening colons
- **WHEN** a block contains line-leading `:bug:`, `:+1:`, `:book:`, `:-1:`, and `:check:` after another emoji or prose line
- **THEN** Visual Edit and preview render the corresponding glyphs while the caret remains in that block
- **AND** HTML export renders those glyphs and canonical source retains every complete shortcode
- **AND** an actual `: definition` line still renders as a definition

#### Scenario: More emoji remain reachable in a compact popup
- **WHEN** the user filters for a newly supported name or navigates beyond the initial 36 candidates
- **THEN** the matching candidates can be selected and confirmed through the compact palette
- **AND** completion, Visual Edit and preview use the same glyph for that name

### Requirement: Redo uses one keyboard shortcut
The editor SHALL bind the Redo action exactly once using the platform-mapped `secondary-y` combination: Ctrl+Y on Windows/Linux and Cmd+Y on macOS. The editor MUST NOT bind Ctrl/Cmd+Shift+Z to Redo. The in-window Edit menu and the localized keyboard shortcut reference SHALL display only the active Redo combination.

#### Scenario: Redo uses Ctrl+Y on Windows and Linux
- **WHEN** the editor runs on Windows or Linux and the user presses Ctrl+Y
- **THEN** the editor invokes the existing Redo action
- **AND** Ctrl+Shift+Z does not invoke Redo

#### Scenario: Redo uses the mapped key on macOS
- **WHEN** the editor runs on macOS and the user presses Cmd+Y
- **THEN** the editor invokes the existing Redo action
- **AND** Cmd+Shift+Z does not invoke Redo

#### Scenario: Redo shortcut surfaces show one combination
- **WHEN** the user views Edit -> Redo or opens the keyboard shortcut reference
- **THEN** Redo is documented with Ctrl+Y on Windows/Linux or Cmd+Y on macOS
- **AND** no second Redo shortcut is shown

#### Scenario: Redo behavior is otherwise unchanged
- **WHEN** the user invokes Redo through Ctrl/Cmd+Y or the Edit menu
- **THEN** the existing redo history operation and status feedback are used

### Requirement: Visual Edit link and footnote navigation icons
Visual Edit SHALL attach a resolved navigation target to each actionable inline link run (including reference-style links and bare `#fragment` heading links whose destination was resolved) and each footnote reference run. Visual Edit SHALL NOT paint an open icon after those labels. Holding the platform secondary modifier (Ctrl on Windows and Linux, Cmd on macOS) and clicking the rendered label SHALL navigate without mutating document text: for a URL target the editor SHALL open the destination with the platform URL opener; for a heading target the editor SHALL jump to that heading; for a footnote reference the editor SHALL move the source caret to the matching footnote definition block and scroll that block into view. A click without that modifier SHALL update the source selection for editing and SHALL NOT open the destination. Constructs without a resolvable destination SHALL stay non-navigable.

#### Scenario: Inline and reference-style links open with the secondary modifier
- **WHEN** a Visual Edit prose block contains an inline link, a resolved reference-style link, or a bare `#fragment` heading link
- **THEN** no open icon is shown after the link label
- **AND** clicking the label with the platform secondary modifier held opens the resolved destination
- **AND** clicking the label without that modifier places or extends the source selection without opening the destination

#### Scenario: Footnote reference jumps to its definition
- **WHEN** a Visual Edit prose block contains a footnote reference whose definition exists in the document
- **THEN** no jump icon is shown after the superscript footnote label
- **AND** hovering the label still shows the definition tooltip
- **AND** clicking the label with the platform secondary modifier held moves the caret to the footnote definition block and scrolls it into view

#### Scenario: Unresolved constructs stay non-navigable
- **WHEN** bracketed text does not resolve to a link or footnote reference
- **THEN** Visual Edit does not navigate when that text is clicked, with or without the secondary modifier

### Requirement: Visual Edit footnote and link-definition fidelity
Visual Edit SHALL resolve footnote references against document-scoped footnote definitions during per-block inline parsing, rendering an unfocused footnote reference as superscript visible text without exposing the surrounding `[^` `]` markers as literal runs. Visual Edit SHALL present each footnote definition as a single source-backed block whose range covers the authored `[^label]:` marker and its definition body, and SHALL NOT split the marker into an Unsupported source island while emitting the body as an ordinary paragraph. Gaps that contain only link reference definition lines (`[label]: url`) SHALL remain source-backed and editable, and SHALL NOT be classified as Unsupported source islands with island chrome; fenced-code lines shaped like definitions remain excluded from definition collection.

#### Scenario: Notes sample footnote reference renders as superscript
- **WHEN** a Visual Edit document contains `text.[^links]` together with a later `[^links]: …` definition
- **THEN** the prose block's editable runs include a superscript footnote label and do not emit literal `[` / `^links` / `]` runs for that reference

#### Scenario: Notes sample footnote definition stays one block
- **WHEN** a document contains `[^links]: Links can point to project pages, files, and useful references.`
- **THEN** Visual Edit exposes one footnote-definition block whose source range covers both the `[^links]:` marker and the definition body
- **AND** that block is not an Unsupported source island
- **AND** the definition body is not also emitted as a separate ordinary paragraph block

#### Scenario: Link reference definition gap is not a source island
- **WHEN** a document ends with a standalone `[markion-repo]: https://github.com/willmove/markion` definition line that is not inside a fenced code block
- **THEN** Visual Edit covers that source with a non-island reference-definition block
- **AND** the corresponding reference-style link elsewhere in the document continues to resolve as a link

#### Scenario: Footnote stub collection does not shift in-block ranges
- **WHEN** Visual Edit appends document footnote definition stubs so a prose block's footnote references resolve
- **THEN** every editable run and reveal group for that prose block remains inside the block's own source range

### Requirement: Incremental derivation preserves indented continuations
Incremental preview/visual block derivation (`SourceMappedCache::update` and region reuse) SHALL produce block structures identical to a full-document derivation for list items and block quotes whose continuation content is separated by blank lines and indented by the container's marker width (including 2–3 space indents and indented code fences). This equivalence SHALL hold in release builds, not only under the debug-assertions oracle.

#### Scenario: Ordered list item with indented continuation paragraph
- **WHEN** a document contains `1. item`, a blank line, a 3-space-indented continuation paragraph, a blank line, and `2. two`, and any single-character edit is applied
- **THEN** the derived blocks keep the continuation paragraph inside item 1 and item numbering intact, identical to a fresh full parse of the same text

#### Scenario: Quote nested in a list item with following continuation
- **WHEN** a list item contains an indented block quote and a further indented continuation paragraph separated by blank lines, and the document is edited
- **THEN** the quote and continuation remain attached to their list item in the derived blocks, identical to a fresh full parse

#### Scenario: Region boundaries never split a container
- **WHEN** `split_regions` processes text where a blank line is followed by a line starting with whitespace (container continuation or indented fence)
- **THEN** no region boundary is inserted at that line

#### Scenario: Debug builds detect incremental mismatches via fallback counter
- **WHEN** the incremental result would differ from full derivation in a debug build
- **THEN** the full-fallback counter increments, and regression tests assert it stays constant for the covered fixtures

### Requirement: Blockquote nested content stays inside the quote in preview
The derived preview model SHALL keep content nested inside a blockquote attached to that blockquote. List items (ordered, unordered, and task list items) authored inside a blockquote SHALL be derived as children of the blockquote's preview block, never as top-level preview blocks. The rendered preview SHALL display those nested list items inside the blockquote container (within its left border and quote styling), with ordered items numbered according to the list's start index and successive items, unordered items shown with bullet markers, and task list items shown with their checked state. Nested list levels inside a blockquote SHALL retain their relative indentation level. Text extraction, statistics, export, math collection, and preview selection/copy SHALL include the text of list items nested inside blockquotes.

#### Scenario: Ordered list inside a blockquote renders inside the quote
- **WHEN** the document contains a blockquote with an ordered list (e.g. `> 1. first` / `> 2. second`)
- **THEN** the preview renders the list items inside the blockquote container, numbered 1, 2, ...
- **AND** no top-level list block for those items appears outside the quote

#### Scenario: Ordered list start index is honored inside a blockquote
- **WHEN** the document contains a blockquote whose ordered list starts at a number other than 1 (e.g. `> 3. third`)
- **THEN** the preview numbers the nested items starting from that number

#### Scenario: Unordered and task lists inside a blockquote
- **WHEN** the document contains a blockquote with unordered or task list items
- **THEN** the preview renders them inside the blockquote container with bullet markers or the correct checked state

#### Scenario: Nested list levels inside a blockquote
- **WHEN** the document contains a blockquote with a list that itself contains a nested list
- **THEN** the preview renders all levels inside the blockquote container with relative indentation preserved

#### Scenario: Quoted list text reaches derived consumers
- **WHEN** the document contains a blockquote with list items and the user views stats, selects and copies preview text spanning the quote, exports the document, or the quote contains inline math
- **THEN** the list item text is included in the statistics, copied text, exported output, and math rendering respectively

#### Scenario: Blockquote without nested blocks is unchanged
- **WHEN** the document contains a blockquote with only paragraph text
- **THEN** the derived preview block and its rendering are unchanged from previous behavior

### Requirement: Visual Edit preserves ordered blockquote child flow
The derived Markdown model SHALL preserve supported paragraphs, thematic breaks, and list items nested in a blockquote as one child flow in authored order. Split Preview and Read SHALL render that flow in the same order. Visual Edit SHALL project each supported quoted leaf exactly once through a disjoint, contiguous, UTF-8-safe canonical source range carrying its blockquote context, and SHALL render ordered, unordered, nested, and task-list items inside the quote presentation rather than as top-level rows or `Unsupported` source islands. Quote and inner list/task prefixes SHALL retain exact source mappings for progressive reveal and structural editing. Authored straight quotes or other smart-punctuation candidates in otherwise supported quoted prose SHALL remain rendered editable text and SHALL NOT alone force the quoted flow into a complete source island. All derived quote flow, prefix, and presentation metadata SHALL follow the existing per-document-version cache and incremental/full-equivalence rules.

#### Scenario: Mixed quoted prose and ordered list retains authored order
- **WHEN** a blockquote contains an introductory paragraph, an ordered list, and a trailing paragraph
- **THEN** Split Preview, Read, and Visual Edit present the introduction, list items, and trailing paragraph in authored order
- **AND** every list item appears exactly once inside the blockquote presentation

#### Scenario: Quoted list variants remain inside the quote
- **WHEN** a blockquote contains unordered, task-list, non-1-start ordered, or nested list items
- **THEN** Visual Edit renders their bullet, checked state, ordered number, and relative indentation inside the quote styling
- **AND** none of the supported rows is marked `Unsupported` solely because it is nested in the blockquote

#### Scenario: Quoted leaf ranges are exact and non-overlapping
- **WHEN** the source-mapped visual model is derived for a blockquote containing multiple paragraphs, blank quoted separators, and list items
- **THEN** each canonical source byte in the supported quote belongs to exactly one ordered quoted leaf or quote-context whitespace row
- **AND** all owned ranges and prefix ranges are UTF-8 boundaries, monotonically ordered, and non-overlapping

#### Scenario: Composite quote and list prefixes remain editable
- **WHEN** the caret enters or structurally edits a quoted list prefix such as `> 1. ` or `> - [x] `
- **THEN** Visual Edit reveals only the exact required quote or inner-list marker layer
- **AND** Enter continues the combined quote/list prefix while Backspace demotes the innermost list structure before removing the quote structure
- **AND** each action is one canonical source mutation with exact selection and undo/redo restoration

#### Scenario: Smart-punctuation candidates do not create a source island
- **WHEN** supported quoted prose or a quoted list item contains authored ASCII double quotes, single quotes, or dash sequences recognized by smart punctuation
- **THEN** Visual Edit keeps the authored punctuation as source-exact rendered editable text
- **AND** the enclosing quoted flow does not become a complete source island solely because Preview would substitute different punctuation glyphs

#### Scenario: Incremental quoted edit equals fresh full derivation
- **WHEN** the user inserts, deletes, or replaces UTF-8 text or a structural marker inside one quoted paragraph or list item
- **THEN** incremental derivation produces the same ordered child variants, quote context, prefixes, content, and byte ranges as a fresh full-document derivation
- **AND** unaffected quoted siblings retain stable visual identities when their source lineage is proven unchanged

#### Scenario: Quoted flow stays version-cached
- **WHEN** the user moves the caret, changes selection, scrolls, or repaints a mixed blockquote/list flow without mutating document text
- **THEN** the document version and cached quoted visual model remain unchanged
- **AND** GPUI rendering does not reparse the blockquote or rebuild derived Markdown state

#### Scenario: Quoted and document-level thematic breaks keep their placement
- **WHEN** a blockquote contains a thematic break between paragraphs and a document-level thematic break follows the quote
- **THEN** Split Preview, Read, and Visual Edit render the first horizontal line between the paragraphs inside the quote and the second below the quote
- **AND** Visual Edit assigns the quoted break and its quote markers to source ranges without overlap or a raw-source fallback

### Requirement: Visual Edit block chrome SHALL preserve document content geometry
Visual Edit SHALL lay out equivalent top-level rendered content on the same document content axis and with the same available column width as its Read-mode presentation, except for intentional Markdown-semantic indentation or component-internal editing chrome. Block-operation and drag affordances SHALL remain outside normal content flow and SHALL NOT change measured content bounds, row height, or line wrapping when they appear, disappear, gain focus, or become unavailable.

#### Scenario: Top-level prose and media share the document axis
- **WHEN** an unfocused Visual Edit document contains top-level headings, paragraphs, images, formulas, code, or other rendered blocks without semantic indentation
- **THEN** their outer content presentations use the shared document column rather than separate transformable and non-transformable leading gutters
- **AND** equivalent Read-mode content uses the same leading axis and available column width

#### Scenario: Hover and focus chrome do not reflow content
- **WHEN** a transformable block gains or loses hover, caret ownership, menu availability, or drag-grip visibility
- **THEN** the block's content bounds, row height, and wrapped-line breaks remain unchanged solely because of that presentation state
- **AND** showing or hiding the chrome does not change document or derived-cache state

#### Scenario: Semantic indentation remains intentional
- **WHEN** a Visual Edit block is a nested list item, blockquote, source-backed editor, table, image field editor, or another construct with semantic or component-internal indentation
- **THEN** that indentation remains part of the construct's presentation
- **AND** no additional block-operation gutter is added to its normal-flow width

### Requirement: Visual Edit blockquote and GFM alert fidelity
Visual Edit SHALL render blockquote content without discarding authored structure. A blockquote that opens with a GFM alert marker line (`> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, or `[!CAUTION]`) SHALL present that line as a styled callout title row within the same visual quote group as the alert body, not as a raw-source island or other unstyled block. Quoted paragraphs written across consecutive lines (lazy continuation) SHALL preserve the authored line breaks in the rendered row. Every blockquote byte SHALL keep exactly one visual owner, and focusing a callout title row SHALL reveal its exact authored source line through the same progressive marker-reveal behavior as other hidden blockquote markers.

#### Scenario: GFM alert renders as a callout title plus body
- **WHEN** the document contains a GFM alert such as `> [!NOTE]` followed by one or more quoted body lines and Visual Edit is active
- **THEN** the marker line renders as a callout title row labeled for the alert kind inside the quote group's visual styling
- **AND** the body lines render as quoted content directly below the title row
- **AND** no raw-source island or unsupported block appears for the marker line

#### Scenario: Focusing the callout title reveals its source
- **WHEN** the caret enters the callout title row in Visual Edit
- **THEN** the row reveals its exact authored source line (for example `> [!NOTE]`) as an editable, byte-exact range
- **AND** leaving the row restores the rendered title without changing document text, version, or derived caches

#### Scenario: Alert with no body still shows its title
- **WHEN** a blockquote consists solely of a GFM alert marker line with no following content
- **THEN** Visual Edit renders the callout title row for that line without emitting a raw-source island

#### Scenario: Multi-line quoted paragraphs keep line breaks
- **WHEN** a quoted paragraph continues over consecutive source lines (for example `> line one` then `> line two` with no blank separator)
- **THEN** the rendered row shows the lines separated by a line break
- **AND** inline formatting, links, and the quote group's markers continue to map byte-exactly to the source

#### Scenario: Unknown alert markers stay literal text
- **WHEN** a blockquote contains a marker line with an unrecognized type such as `> [!CUSTOM]`
- **THEN** the marker text renders as literal paragraph text on its own line without callout styling
- **AND** any following quoted line renders below the line break

#### Scenario: Structural quote separator lines are unchanged
- **WHEN** a blockquote contains bare `>` separator lines between paragraphs
- **THEN** those lines keep their current whitespace-row rendering and the quote group remains visually contiguous

### Requirement: Visual Edit partitions prose around nested Markdown images

When Visual Edit presents a paragraph or heading whose source range contains one or more nested Markdown images that are also emitted as their own image blocks, it SHALL partition those ranges into disjoint visual rows in document order: the prose before each image, the image as a rendered image row, and any leftover prose after the last image as a continuation row. Each source byte in the region SHALL belong to exactly one visual row. The image row SHALL use the same Visual Edit image presentation as a standalone image block (bounded preview, caption, missing-resource placeholder) and SHALL NOT fall back to a conservative raw-source island solely because the image originated inside the prose block. Continuation rows SHALL keep the parent construct's kind for headings and paragraphs, including quote context when the parent is a blockquote leaf. List items that contain inline Markdown images are out of scope for this requirement.

#### Scenario: Adjacent-line image without a blank line

- **WHEN** Visual Edit displays a paragraph whose last line is a Markdown image and the preceding prose line has no blank line before it
- **THEN** the prose renders as a normal editable paragraph row
- **AND** the image renders below it as a bounded image preview, not as a gray source island
- **AND** the image alt text is not duplicated as ordinary paragraph copy

#### Scenario: Same-line text surrounding an image

- **WHEN** Visual Edit displays a paragraph of the form `text ![alt](url) more`
- **THEN** the leading text, the image, and the trailing text appear as three disjoint visual rows in that order
- **AND** no row is force-marked as an unsupported source island due to range overlap

#### Scenario: Multiple images in one paragraph

- **WHEN** Visual Edit displays a paragraph that contains two Markdown images with prose between them
- **THEN** visual rows alternate prose and image in source order
- **AND** every source byte of the paragraph is owned by exactly one row

#### Scenario: Image-only and blank-line-separated images stay unchanged

- **WHEN** Visual Edit displays a paragraph that is only a Markdown image, or a prose paragraph separated from an image by a blank line
- **THEN** the image still renders as a single image row
- **AND** the prose paragraph (when present) remains a separate row whose source range does not overlap the image

#### Scenario: Quoted paragraph leaves keep quote context

- **WHEN** Visual Edit displays a blockquote paragraph that contains a nested Markdown image
- **THEN** each partitioned prose row and the image row remain inside the same quote boundary
- **AND** the image still renders as a bounded preview rather than a raw-source island

### Requirement: Structural Format actions have default keyboard shortcuts
The editor SHALL provide platform-appropriate default keyboard shortcuts for the existing Ordered List, Unordered List, Task List, Blockquote, and Code Fence actions. On Windows and Linux the defaults SHALL be `Ctrl+Shift+[`, `Ctrl+Shift+]`, `Ctrl+Shift+X`, `Ctrl+Shift+Q`, and `Ctrl+Shift+K`, respectively; on macOS the same keys SHALL use `Cmd` in place of `Ctrl`. Invoking an action's effective shortcut SHALL perform the same Markdown transformation as invoking that action from the Format menu. Each action SHALL participate in the existing customizable-shortcut behavior and SHALL expose its effective binding both beside its Format-menu label and in the localized Editing section of the in-app shortcut reference.

#### Scenario: Windows and Linux defaults match the reference mapping
- **WHEN** the editor runs on Windows or Linux with no overrides for the five structural Format actions
- **THEN** Ordered List uses `Ctrl+Shift+[`, Unordered List uses `Ctrl+Shift+]`, Task List uses `Ctrl+Shift+X`, Blockquote uses `Ctrl+Shift+Q`, and Code Fence uses `Ctrl+Shift+K`

#### Scenario: macOS defaults use the platform modifier
- **WHEN** the editor runs on macOS with no overrides for the five structural Format actions
- **THEN** the same actions use `Cmd+Shift+[`, `Cmd+Shift+]`, `Cmd+Shift+X`, `Cmd+Shift+Q`, and `Cmd+Shift+K`, respectively

#### Scenario: Shortcut dispatch matches the Format menu action
- **WHEN** the user invokes the effective shortcut for one of the five actions while a document can be formatted
- **THEN** the editor applies the same ordered-list, unordered-list, task-list, blockquote, or fenced-code transformation that the matching Format-menu item applies

#### Scenario: New shortcuts are discoverable and customizable
- **WHEN** the user opens the Format menu or the Editing section of the in-app shortcut reference
- **THEN** all five actions display their effective platform-specific bindings
- **AND** assigning or resetting an override updates dispatch and both displayed locations through the existing shortcut-customization behavior

### Requirement: Nested container derivation preserves source ownership without crashing
The Markdown parser SHALL preserve the destination container selected when each list item begins, even when a blockquote or nested list begins before that item is flushed. A list item outside a blockquote MUST remain a document-level block, and a list item inside a blockquote MUST remain a child of that quote. Preview and Visual Edit derivation SHALL expose the resulting blocks in authored order through non-reversed, in-bounds, UTF-8-safe source ranges. A blockquote emitted separately from its containing list item SHALL begin at or after the containing item's derived range end. If any malformed derived leaf nevertheless reaches Visual Edit, the editor SHALL preserve its canonical source through a conservative source-backed fallback and MUST NOT panic or terminate the application.

#### Scenario: List contains a blockquote that contains a list
- **WHEN** a document-level list item contains a blockquote whose body contains another list item
- **THEN** the outer item remains a document-level preview block and the inner item remains a child of the blockquote
- **AND** the outer item's derived range ends no later than the blockquote range begins
- **AND** Visual Edit projects the document without reversed, overlapping ownership or process termination

#### Scenario: Nested topology preserves UTF-8 and CRLF boundaries
- **WHEN** the same list-blockquote-list topology contains CJK text or emoji and uses LF or CRLF line endings
- **THEN** every preview and visual source-range endpoint is a valid UTF-8 boundary within the canonical source
- **AND** the complete source remains covered in authored order

#### Scenario: Ordinary list and quote nesting remains unchanged
- **WHEN** a document contains only nested lists, only a blockquote containing a list, or a list containing a paragraph-only blockquote
- **THEN** its items retain their correct document or quote ownership and existing rendered semantics
- **AND** no new unsupported source fallback is introduced solely by those supported topologies

#### Scenario: Invalid derived range falls back safely
- **WHEN** an internal malformed preview leaf presents a reversed, out-of-bounds, or non-UTF-8-boundary source range to Visual Edit derivation
- **THEN** Visual Edit does not index the canonical text with that range and does not panic
- **AND** the affected authored bytes remain available through conservative source-backed coverage

### Requirement: Visual Edit partitions a leading same-line Markdown image

When Visual Edit presents a paragraph or heading that **starts** with a nested Markdown image (the image source range and the parent source range share the same start offset) and then continues with trailing prose in the same parent range, it SHALL partition into disjoint visual rows in document order: the image as a rendered image row, then leftover prose as a continuation row of the parent kind. The authored `![alt](url)` bytes SHALL belong only to the image row. Visual Edit SHALL NOT also present those bytes as a conservative source island, as visible syntax under the image preview, or as leaked alt/destination copy in the continuation row. List items that contain inline Markdown images remain out of scope.

#### Scenario: Leading same-line image plus trailing prose

- **WHEN** Visual Edit displays a paragraph of the form `![alt](url)trailing text` (the image is the first construct; trailing prose follows on the same line with no blank line)
- **THEN** the image renders as a bounded image preview
- **AND** the trailing text renders as a normal editable paragraph row below it
- **AND** the complete authored `![alt](url)` syntax does not appear as a source island or as visible copy under the preview
- **AND** no row is force-marked as an unsupported source island due to range overlap

#### Scenario: Leading image in a heading or quoted paragraph

- **WHEN** Visual Edit displays a heading or a blockquote paragraph that starts with a nested Markdown image and continues with trailing prose
- **THEN** the image and leftover prose still partition into disjoint rows
- **AND** quoted rows keep the same quote boundary
- **AND** the authored image syntax is not duplicated under the preview

#### Scenario: Prose-before-image and image-only cases stay unchanged

- **WHEN** Visual Edit displays `text ![alt](url) more`, an image-only paragraph, or a prose paragraph separated from an image by a blank line
- **THEN** those shapes keep their existing partitioned or standalone image presentation
- **AND** they do not regress into overlapping source islands

### Requirement: Data-URI payloads are elided across every Visual Edit source surface
Every Visual Edit surface that displays authored data-URI bytes SHALL elide the opaque payload (the bytes after the RFC 2397 comma) into the same atomic summary token used by the image source toggle: `…{size}…` framed by ellipsis marks with a human-readable binary-unit size, rendered with distinct chip styling. This SHALL cover the image source payload editor, raw-HTML block payload editors, source-island fallback rows, caret-revealed inline Markdown image runs and inline `<img>` atoms in prose (paragraphs, headings, list items, quote leaves, footnote text), and revealed inline link destinations. The structural bytes around an elided payload (Markdown delimiters, `data:` scheme, media type, `;base64,` marker, HTML attribute quoting) SHALL stay verbatim and editable.

Each elided token SHALL behave as one atomic unit on every surface that shows it: the caret snaps to its boundaries and never rests inside, selection edits replace the entire elided byte range through one exact canonical source replacement, and adjacent Backspace/Delete removes the whole payload with a single Undo restoring it. Elision SHALL be deterministic per document version, not dependent on how the surface is opened, and a surface without any data-URI payload SHALL render byte-for-byte as before this requirement. Read mode and Split Preview are unaffected.

#### Scenario: Raw-HTML image block payload elides its src data URI

- **WHEN** Visual Edit shows a standalone raw-HTML block containing `<img src="data:image/png;base64,AAAA…">` and its source payload is expanded
- **THEN** the payload editor shows the tag with the `src` attribute's data-URI payload collapsed into one size-labeled token while the surrounding tag and attribute syntax stay verbatim and editable

#### Scenario: Caret-revealed inline image elides in prose

- **WHEN** the caret or a selection endpoint enters an inline Markdown image `![alt](data:…)` or inline `<img src="data:…">` atom inside prose and the authored bytes are revealed
- **THEN** the revealed run shows the structural syntax verbatim with the opaque payload collapsed into the same token
- **AND** leaving the range restores the rendered atom without changing the document version

#### Scenario: Revealed link destination with a data URI elides

- **WHEN** an inline link `[label](data:…)` is revealed by the caret in Visual Edit
- **THEN** its destination payload appears as the same token instead of verbatim bytes

#### Scenario: Source-island fallback elides unprovable image spans

- **WHEN** a data-URI image whose exact span cannot be proven renders through the source-island fallback
- **THEN** the island row shows the elided token instead of the raw payload

#### Scenario: Prose that merely mentions data does not elide

- **WHEN** revealed source contains text like `(see data:foo,bar)` whose `data:` run lacks a media type and URI delimiters
- **THEN** no elision is applied and the text renders verbatim

#### Scenario: Atomic deletion works on every surface

- **WHEN** the caret sits at an elided token's trailing edge in an HTML payload, source island, or revealed run and the user presses Backspace (or forward-Delete at the leading edge)
- **THEN** one exact canonical replacement removes the whole opaque payload and a single Undo restores it

### Requirement: Image render cache identity is content-exact and repaint-bounded
Every image source presented by preview or Visual Edit SHALL carry a cache identity that distinguishes different normalized local or remote locations and different complete data-URI bytes. For a data URI, identity derivation SHALL consume the complete URI during document-version derivation and SHALL NOT sample only selected regions. Repaint, cache lookup, claim reconciliation, and source-toggle presentation MUST reuse a constant-size identity without rescanning or cloning the complete data URI. Identity derivation SHALL remain part of the existing per-document-version derived-state lifecycle.

#### Scenario: Large data URIs differ outside previous samples
- **WHEN** two valid data-URI images have the same byte length and identical head, middle, and tail regions but differ elsewhere
- **THEN** preview and Visual Edit assign different render-cache identities
- **AND** each surface displays the raster produced from its own complete source

#### Scenario: Editing an unsampled payload byte invalidates the raster
- **WHEN** an edit changes bytes of a large data URI without changing its length or the former sampled regions
- **THEN** the next document version carries a different image identity
- **AND** the old ready or failed cache result is not reused for the edited image

#### Scenario: Repainting does not scan the payload
- **WHEN** unrelated interaction state causes repeated repaints of a document containing a multi-megabyte data-URI image
- **THEN** deterministic counters show no complete-payload hash or clone in repaint, claim reconciliation, or cache lookup
- **AND** the precomputed identity is reused from version-cached derived state

### Requirement: Extended inline candidates preserve source provenance across parser events
Markion SHALL recognize supported `~subscript~` syntax even when `pulldown-cmark` divides one authored candidate across adjacent text events, including when the closing delimiter is at the end of a paragraph. Reconstructing an extended-inline candidate MUST use original source provenance, MUST NOT cross a non-text semantic event, and MUST preserve escaped single-tilde text and GFM `~~strikethrough~~` semantics.

#### Scenario: Trailing subscript uses the default parser
- **WHEN** the default parser reads `H~2~` at the end of a paragraph with strikethrough enabled
- **THEN** the document AST contains text `H` followed by a subscript containing `2`
- **AND** preview and export consumers receive the same subscript structure

#### Scenario: Strikethrough remains owned by GFM parsing
- **WHEN** the default parser reads `~~strike~~` or text containing a closing double-tilde delimiter
- **THEN** the input retains its existing GFM strikethrough interpretation
- **AND** no part of the double-tilde construct is emitted as a subscript

#### Scenario: Escaped tilde remains literal
- **WHEN** an authored backslash escapes a single tilde that would otherwise resemble a subscript delimiter
- **THEN** the parser does not reconstruct that escaped marker into a subscript
- **AND** the resulting visible text matches the existing escape semantics

### Requirement: Invalid text offsets are contained at UTF-8 boundaries
Editor operations that consume stale, out-of-range, reversed, or mid-codepoint caret and selection offsets SHALL clamp or collapse them to valid UTF-8 boundaries before slicing canonical text. This behavior is defensive invariant containment and SHALL NOT imply support for otherwise invalid or unparsed Markdown constructs.

#### Scenario: Invalid selection reaches a text consumer
- **WHEN** copy, cut, find-prefill, link editing, or navigation receives a selection containing an invalid UTF-8 boundary
- **THEN** the operation does not panic or slice at an invalid boundary
- **AND** an unprovable selection collapses without mutating document text

### Requirement: Terminal Visual Edit newlines own a blank caret row

When an unquoted paragraph or heading reaches the document tail, Visual Edit SHALL represent its terminal line ending and any following whitespace as a source-backed `Whitespace` row. The first terminal Enter SHALL therefore place the source caret on a real blank visual row immediately, and further terminal Enter presses SHALL grow that same tail row instead of alternating between a hidden paragraph marker and a whitespace row. This derived ownership SHALL preserve the canonical Markdown bytes and contiguous, non-overlapping visual source coverage.

#### Scenario: First Enter after terminal prose creates the blank row
- **WHEN** the user places the Visual Edit caret after terminal paragraph text and presses Enter once
- **THEN** the inserted line ending is owned by a terminal `Whitespace` row whose range reaches the document end
- **AND** the caret paints at the blank row rather than at the end of the preceding text

#### Scenario: Consecutive terminal Enter presses keep one row model
- **WHEN** the user presses Enter repeatedly at the document tail
- **THEN** every press extends the source-backed terminal whitespace range by one authored line ending
- **AND** Visual Edit does not alternate between paragraph-marker and whitespace-row caret layouts

#### Scenario: Terminal line-ending ownership preserves source fidelity
- **WHEN** terminal prose uses LF or CRLF line endings
- **THEN** the paragraph or heading and terminal whitespace blocks provide contiguous, non-overlapping coverage through the document end
- **AND** the canonical source bytes are unchanged by the visual partition

### Requirement: Source editor IME candidate geometry
The source editor SHALL report a non-empty platform text-input rectangle at the requested composition anchor. During one IME composition, successive preedit replacements SHALL keep the candidate anchor at the composition start unless the edited row itself moves, including when typewriter mode recenters the source viewport. This behavior SHALL apply on Linux Wayland without changing document text, selection semantics, or other platforms' native input behavior.

#### Scenario: Typewriter composition stays at the visible source caret
- **WHEN** an IME composition starts in the source editor while typewriter mode has centered the active row
- **THEN** the platform candidate rectangle has positive caret width and current source line height
- **AND** its origin is the visible composition anchor rather than the window origin

#### Scenario: Preedit growth keeps a stable anchor
- **WHEN** one source-editor composition replaces its marked text with successively longer preedit strings
- **THEN** each platform candidate rectangle remains anchored at the same source insertion position
- **AND** the input method does not derive horizontal placement from the changing preedit length

#### Scenario: Ordinary source editing retains accurate candidate placement
- **WHEN** typewriter mode is disabled and an IME composition starts or updates in the source editor
- **THEN** the candidate rectangle remains non-empty and aligned with the requested source composition anchor

#### Scenario: A source line grows before the next paint
- **WHEN** the input service requests geometry inside the active composition at a line end before the new glyphs have been shaped
- **THEN** the editor returns a non-empty rectangle anchored at the visible insertion point
- **AND** unrelated source ranges retain their own geometry

### Requirement: Underlined inline HTML in Visual Edit

Visual Edit SHALL render well-paired inline `<u>` and `<ins>` elements with underline and hidden tag syntax, including elements inside Markdown link labels, headings, lists, blockquotes, and table cells. Tag names SHALL be case-insensitive and existing supported ignorable attributes SHALL remain accepted. Underline SHALL compose with surrounding Markdown and HTML styles and SHALL end at the matching closing element. Link labels SHALL retain their exact destination and navigation metadata.

#### Scenario: Imported table of contents uses underlined links
- **WHEN** an unfocused paragraph contains `[<u>第一章 项目概述</u>    4](#_toc232450996)`
- **THEN** the label displays `第一章 项目概述    4` with its title underlined and its destination preserved
- **AND** neither the HTML tags nor Markdown link delimiters appear as ordinary label text

#### Scenario: Underline composes with other styles
- **WHEN** supported inline `u` or `ins` elements contain nested Markdown or HTML formatting
- **THEN** their content retains both underline and the nested styles
- **AND** neighboring text outside the element does not inherit its underline

#### Scenario: Focusing an underlined link reveals exact source
- **WHEN** a caret or selection endpoint enters an underlined link label
- **THEN** the complete safe containing link group is revealed exactly once
- **AND** all caret mappings remain UTF-8 safe and document text, version, and derived caches remain unchanged

### Requirement: Literal markup and malformed HTML remain source faithful

Visual Edit SHALL distinguish Markdown-escaped punctuation and entity-decoded text from actual inline HTML events. Escaped markup SHALL retain literal meaning, including at the start of a Markdown link or formatting group. HTML pair validation SHALL use matching tag names, not merely equivalent style effects; invalid pairs and unsupported attributes SHALL retain source-backed fallback without dropping source bytes.

#### Scenario: Escaped TOC title and tag text stay literal
- **WHEN** source contains `\*\*目  录\*\*` or `[\<u>第一章 项目概述\</u>    4](#_toc232450996)`
- **THEN** the visible stars and angle-bracket tag text remain literal and only escape backslashes and link delimiters are hidden
- **AND** the literal tag text does not acquire semantic underline formatting

#### Scenario: Style aliases are not matching HTML tags
- **WHEN** source contains a mismatched pair such as `<u>text</ins>` or `<em>text</i>`
- **THEN** Visual Edit preserves the authored malformed element through conservative source rendering
- **AND** it does not silently hide the mismatched tags as a valid pair

### Requirement: Visual caret and blank rows agree with source lines
Visual Edit SHALL paint the caret on the source-backed line that receives subsequent input. A source position before an authored line ending SHALL remain on the preceding content row; a position after that ending SHALL belong to the following line. Blank-row pointer placement and vertical navigation SHALL resolve to positions on their displayed source lines, including EOF, LF, and CRLF. Interaction alone SHALL preserve document text, version, undo history, and derived caches.

#### Scenario: Bare heading before a terminal newline
- **WHEN** the source caret is immediately after `#` in a heading followed by a newline
- **THEN** the visual caret is beside the revealed marker on the same line
- **AND** typing or switching to Source mode agrees with that position

#### Scenario: Clicking below a heading or paragraph
- **WHEN** the user clicks a terminal blank line below a heading or paragraph
- **THEN** the caret resolves after the preceding line ending
- **AND** typing inserts on the clicked line without appending to the preceding content

#### Scenario: Distinct consecutive blank lines
- **WHEN** a document has consecutive blank lines, including whitespace-only lines and CRLF endings
- **THEN** each displayed blank line has a distinct valid source-line target
- **AND** Up/Down navigation, pointer placement, and the caret share that mapping

#### Scenario: Structural and formatted neighboring rows
- **WHEN** the caret crosses boundaries of headings, paragraphs with inline formatting, lists, or quotes
- **THEN** its painted line agrees with the line receiving Unicode typing or IME composition
- **AND** undo restores the exact original source

### Requirement: Visual Edit preserves whitespace-only list tail lines
Visual Edit SHALL preserve individually addressable lines in a list item's trailing whitespace, including lines containing spaces or tabs. Source-to-display mapping SHALL retain their line breaks without moving horizontal whitespace onto the preceding content line. Canonical source bytes SHALL remain unchanged by rendering, and per-version derived caches SHALL remain reusable during caret-only interaction.

#### Scenario: Consecutive Enter after a nested item with whitespace-only following lines
- **WHEN** a user continues a nested list item, exits its empty continuation with Enter, and presses Enter repeatedly before a whitespace-only line containing spaces or tabs
- **THEN** the caret remains below the original item after exit and moves down for every subsequent newline
- **AND** this holds with LF or CRLF, at document end and before subsequent content

#### Scenario: Pointer placement and typing use the same blank-line position
- **WHEN** the user clicks a displayed blank line following a list item and types text
- **THEN** input is inserted at that line's canonical source offset
- **AND** Undo restores the exact source whitespace and caret position

#### Scenario: Inline syntax and blank lines preserve separate ownership
- **WHEN** a list item contains inline formatting or links followed by whitespace-only lines
- **THEN** its syntax remains correctly hidden or revealed and every trailing blank line keeps its own source-backed display position
- **AND** the final separator before the next block does not create a duplicate visual line

### Requirement: Spreadsheet clipboard paste becomes a GFM table
When Edit → Paste runs on the document editing surface (not a focused text field, not an image-only clipboard), a rectangular tab-separated plain-text payload SHALL be converted to a GitHub Flavored Markdown table and inserted as one atomic undo step. A payload is rectangular TSV when it has at least two lines, every line contains a tab, and every line has the same number of columns after splitting on tabs (trailing empty columns allowed). The first row SHALL become the header row. A single cell (one line with no tab, or a 1×1 table) SHALL paste as ordinary text, not a one-cell table. Pipe characters and newlines inside cells SHALL be escaped so they do not break the GFM table. Image paste and focused text-field paste SHALL remain unchanged.

#### Scenario: Excel TSV pastes as a GFM table
- **WHEN** the clipboard plain text is `姓名\t年龄\n张三\t18` with no usable HTML, and the user pastes into a document
- **THEN** the inserted Markdown is a GFM table whose header is `姓名` / `年龄` and whose body row is `张三` / `18`
- **AND** undoing once removes the entire paste

#### Scenario: Single cell does not become a table
- **WHEN** the clipboard plain text is a single value with no tab
- **THEN** paste inserts that value as ordinary text

#### Scenario: Non-tabular plain text stays verbatim
- **WHEN** the clipboard contains multiple lines of prose without tabs
- **THEN** paste inserts the text byte-for-byte

### Requirement: Headerless HTML tables use the first row as header
When clipboard HTML converts to a table whose rows are all `<td>` cells (no header cells), the converter SHALL emit a GFM table that uses the first row as the header rather than inserting an empty header row.

#### Scenario: Excel HTML table without th
- **WHEN** the clipboard HTML is a `<table>` of `<td>` cells with at least two rows and no `<th>`
- **THEN** the inserted GFM table uses the first data row as its header row
- **AND** it does not contain a blank header row of empty cells

### Requirement: Merged HTML tables flatten to GFM
When clipboard HTML contains a table with `colspan` or `rowspan`, paste SHALL insert a rectangular GFM table: the spanned value occupies the origin cell and the remaining covered cells are empty. Nested tables inside a cell SHALL still fall back to one raw HTML table. The result SHALL remain a single atomic undo step.

#### Scenario: Colspan flattens instead of raw HTML
- **WHEN** the user pastes an HTML table whose first row is one cell with `colspan="2"` and whose second row has two cells
- **THEN** the inserted text is a GFM table, not a serialized `<table>` element
- **AND** the first header cell holds the spanned text and the second header cell is empty

#### Scenario: Nested table still falls back to raw HTML
- **WHEN** the clipboard HTML is a table whose cell contains another table
- **THEN** paste inserts one raw HTML table for that subtree

### Requirement: Word-style clipboard lists become Markdown lists
When clipboard HTML represents a list as Word `MsoListParagraph` paragraphs or `mso-list` styled runs rather than `<ul>`/`<ol>`/`<li>`, paste SHALL reconstruct nested unordered or ordered Markdown lists from those markers and indent levels. Real `<ul>`/`<ol>` lists SHALL continue to convert as they do today.

#### Scenario: Word fake numbered list
- **WHEN** the clipboard HTML is two `MsoListParagraph` paragraphs with `mso-list` level-1 numbering
- **THEN** the inserted Markdown is an ordered list with those two items

#### Scenario: Word nested bullet list
- **WHEN** the clipboard HTML is a level-1 bullet paragraph followed by a level-2 bullet paragraph
- **THEN** the inserted Markdown is a nested unordered list

### Requirement: Invalid clipboard HTML falls back to Unicode text
When the clipboard offers an HTML flavor that cannot be decoded as UTF-8, Edit → Paste SHALL ignore that HTML flavor and insert using the Unicode plain-text payload, including TSV-to-table conversion when that payload is rectangular TSV.

#### Scenario: Non-UTF-8 HTML still pastes Unicode text
- **WHEN** the clipboard carries invalid-UTF-8 HTML alongside Unicode tab-separated text of a two-by-two grid
- **THEN** paste inserts a GFM table built from the Unicode text rather than reporting an empty clipboard or inserting replacement characters from the HTML

### Requirement: Paste as plain text inserts raw clipboard text
The Edit menu SHALL offer Paste as Plain Text, bound by default to `Ctrl+Alt+V` on Windows and Linux and `Cmd+Option+V` on macOS, customizable through the existing shortcut preferences. Invoking it on the document editing surface SHALL insert the clipboard's Unicode plain text with no HTML conversion and no TSV-to-table conversion, as one atomic undo step. Focused text fields SHALL still receive raw text. Image-only clipboards SHALL follow the existing image import flow. Toggle View Mode SHALL keep `Ctrl+Shift+V` / `Cmd+Shift+V`. The action label SHALL be routed through the i18n layer in every supported interface language and SHALL appear in the keyboard shortcut reference.

#### Scenario: Paste as plain text keeps tabs
- **WHEN** the clipboard holds HTML of a table and Unicode TSV, and the user invokes Paste as Plain Text
- **THEN** the document receives the Unicode TSV (tabs and newlines) rather than a GFM table or converted HTML

#### Scenario: Ordinary paste still converts
- **WHEN** the same clipboard is pasted with Edit → Paste
- **THEN** the document receives converted Markdown (GFM table or formatted HTML conversion)

#### Scenario: Shortcut does not steal toggle view
- **WHEN** the user presses `Ctrl+Shift+V` / `Cmd+Shift+V`
- **THEN** the view mode cycles as before
- **AND** Paste as Plain Text is not invoked

### Requirement: Shared HTML preview honors image dimensions
Standalone HTML blocks and Visual Edit inline HTML image atoms SHALL honor authored `width` and `height` attributes on `<img>` tags. Numeric values and `px` lengths SHALL be treated as CSS pixels; percentage values SHALL be applied to the loaded image's display width. Layout SHALL keep `max-width: 100%` so oversized hints still fit the pane. Read, Split Preview, and unfocused Visual Edit SHALL use the same sized image.

#### Scenario: README logo uses authored pixel size
- **WHEN** an HTML block contains `<img src="assets/markion-logo.svg" alt="Markion logo" width="128" height="128">`
- **THEN** the preview and Visual Edit image present at 128 by 128 logical pixels (subject to max-width of the pane)
- **AND** pending or failed loads still show the existing alt/URL placeholder

#### Scenario: Width-only hint keeps aspect ratio
- **WHEN** an `<img>` has `width="200"` and no height
- **THEN** the rendered image is 200 CSS pixels wide and the height follows the decoded aspect ratio

### Requirement: Visual Edit HTML blocks keep rendered view when focused
Focusing a `VisualBlockKind::Html` row SHALL keep the shared HTML-parts rendering visible. Rendered HTML SHALL flow without an enclosing editor border. An HTML table SHALL keep its own grid borders. The block SHALL expose a collapsible exact source payload editor over the complete authored HTML range (the same render-plus-payload pattern used for diagrams and display math). Expanding, collapsing, or hovering the source control SHALL NOT change document version or invalidate per-version derived caches. The block SHALL NOT be replaced by a bordered whole-block source island solely because it owns the caret.

#### Scenario: Focused HTML table stays rendered
- **WHEN** the caret enters a Visual Edit HTML block that renders as a table or image
- **THEN** the table or image remains visible
- **AND** an exact source payload for the authored HTML is available without replacing the rendered view

#### Scenario: HTML source payload is source-backed
- **WHEN** the user edits the HTML block's source payload
- **THEN** the mutation applies to `MarkdownDocument.text` through the existing dirty-state and undo path
- **AND** the next derived version re-renders the HTML parts from the updated source

#### Scenario: README HTML renders without outer frames
- **WHEN** Visual Edit renders raw HTML containing a README title, language links, badges, navigation links, or a caption
- **THEN** the rendered content appears without an enclosing editor border
- **AND** the source toggle and expanded source field remain available

### Requirement: HTML tables inside wrappers still render as grids
`html_preview_parts` SHALL resolve a `<table>` that appears outside script and style raw-text bodies anywhere inside a raw HTML block, not only when the block's trimmed text starts with `<table`. Prefix and suffix HTML SHALL remain as text/image parts. Nested tables that cannot be gridded SHALL flatten rather than panic.

#### Scenario: Centered wrapper around a table
- **WHEN** a raw HTML block is `<div align="center"><table><tr><td>A</td></tr></table></div>`
- **THEN** the preview and Visual Edit show a visual table grid containing `A`
- **AND** the table is not flattened to a single text run

#### Scenario: Caption after a table is kept
- **WHEN** a raw HTML block is `<table><tr><td>A</td></tr></table><p>caption</p>`
- **THEN** the parts include a table grid followed by a text part containing `caption`

### Requirement: Nested list and quote HTML uses the HTML-parts pipeline
HTML-only regions inside blockquotes and list items SHALL be emitted as `PreviewBlock::Html` in document order with source ranges that do not overlap the parent item's direct text, matching nested fenced-code partitioning. Those nested HTML blocks SHALL render through `html_preview_parts` (including images) in Read, Split Preview, and Visual Edit.

#### Scenario: HTML image inside a list item renders
- **WHEN** a list item contains a nested raw-HTML image such as `<p align="center"><img src="x.png" alt="X"></p>`
- **THEN** Read mode and Visual Edit show the image
- **AND** the list item's source range does not swallow the HTML block's source range

#### Scenario: HTML image inside a blockquote renders
- **WHEN** a blockquote contains an HTML-only paragraph with an `<img>`
- **THEN** the quote renders the image through the shared HTML-parts pipeline rather than flattened alt/URL text

### Requirement: Shared HTML preview preserves common document structure
HTML preview parts SHALL present `<h1>`–`<h6>` with heading typography derived from the rendered body size, `<ul>`/`<ol>`/`<li>` with bullet or decimal markers, and `<pre>` with preserved whitespace and code-slot font. Alignment SHALL honor `left`/`right`/`center` (attribute or `text-align`). Every line of an aligned HTML heading or paragraph SHALL follow its block alignment, including lines separated by `<br>` and lines that wrap within the pane. Inline `color` from allowlisted hex/`rgb()` values and underline from `<u>` SHALL paint on text spans. These presentations apply in Read, Split Preview, and Visual Edit HTML blocks.

#### Scenario: HTML heading uses heading size
- **WHEN** a raw HTML block contains `<h1>Title</h1>`
- **THEN** the text `Title` renders at the document's H1 size, not body size

#### Scenario: HTML list shows markers
- **WHEN** a raw HTML block contains `<ul><li>one</li><li>two</li></ul>`
- **THEN** the preview shows two marked list items rather than unmarked wrapped lines

#### Scenario: HTML pre keeps spaces and newlines
- **WHEN** a raw HTML block contains `<pre>  a\n    b</pre>`
- **THEN** the preview shows the leading spaces and the line break instead of collapsing them to a single space

#### Scenario: Right alignment and underline
- **WHEN** a raw HTML block contains `<p align="right"><u>note</u></p>`
- **THEN** the text is right-aligned and underlined

#### Scenario: README heading, description, and caption are centered
- **WHEN** a raw HTML block contains a centered heading, a centered paragraph with `<strong>`, `<br>`, and a longer second line, or a centered `<sub>` caption with a link
- **THEN** Read, Split Preview, and Visual Edit center each displayed line within the row, including when the description wraps
- **AND** inline styles and links retain their rendering and interaction

### Requirement: HTML table cells render images and links
HTML `<td>`/`<th>` cells SHALL render complete `<img>` tags through the shared image pipeline and SHALL apply `<a href>` as link spans. Empty cells SHALL not result solely because the cell contained only an image tag.

#### Scenario: Image-only table cell
- **WHEN** a raw HTML table cell is `<td><img src="a.png" alt="A"></td>`
- **THEN** the cell shows the image `a.png`
- **AND** the table remains a grid

#### Scenario: Linked text in a table cell
- **WHEN** a cell contains `<a href="https://example.com">ex</a>`
- **THEN** the cell text `ex` is a link to that URL

### Requirement: Attributed supported inline HTML still renders
The Visual Edit supported inline-HTML subset SHALL still render when a recognized tag carries ignorable attributes `class`, `id`, or `clear`. The complete authored tags remain the reveal group. Attributes other than that ignorable set on a style tag SHALL keep the conservative-run path for that tag.

#### Scenario: Classed emphasis stays visual
- **WHEN** an unfocused prose block contains `text <em class="x">em</em> more`
- **THEN** `em` renders as emphasis with tags hidden
- **AND** the block does not collapse into a whole-block source island

#### Scenario: Classed br still breaks
- **WHEN** a prose block contains `a<br class="clear">b`
- **THEN** Visual Edit stacks `b` on the next visual line

### Requirement: Unsupported inline HTML is an inert atom
Unknown, stray, or unpaired inline HTML in a prose block SHALL appear as byte-exact source fragments (inert atoms) in the mixed layout and SHALL reveal that fragment's source range when the caret enters it. Visual Edit SHALL NOT promote the whole paragraph to a source island solely because it contains such tags. The editor SHALL NOT guess a rendered-tree mutation for those tags.

#### Scenario: Unknown tag stays in mixed layout
- **WHEN** an unfocused paragraph contains `Hello <span>x</span> world`
- **THEN** `Hello` and `world` remain rendered prose
- **AND** the `<span>` / `</span>` source is visible as fragments rather than a whole-block island
- **AND** focusing the paragraph does not replace it with a bordered source island

### Requirement: Angle-bracket autolinks are progressive-reveal
Visual Edit SHALL render pulldown-recognized angle-bracket autolinks (`<https://…>`, `<user@example.com>`) as links while unfocused and SHALL reveal the complete `<…>` source group when the caret or a selection endpoint enters that range.

#### Scenario: URL autolink renders
- **WHEN** a paragraph contains `<https://example.com>`
- **THEN** Visual Edit shows a link, not a whole-paragraph source island
- **AND** moving the caret into the construct reveals the authored `<https://example.com>` group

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
- **WHEN** the user turns an empty Visual Edit row into a heading (Format menu, block menu, or slash command), producing source such as `## `
- **THEN** the row renders as an empty heading with revealed prefix while it owns the caret
- **AND** it does not become an Unsupported source island

#### Scenario: Empty-structure presentation does not reparse
- **WHEN** the user moves the caret onto or off an empty heading or empty list row without changing document text
- **THEN** document version, dirty state, undo history, and derived Markdown caches remain unchanged

### Requirement: Remaining Visual Edit source islands use lightweight chrome
Visual Edit SHALL keep an exact source-backed editing affordance for constructs that still have no rendered form (YAML front matter, indented or unclosed fenced code without a payload editor, and residual unsupported gaps that are not empty headings or empty list items). That affordance SHALL use lightweight chrome: code-slot font, a faint distinct background or left accent, and tight padding that does not insert a large bordered card into the document flow. Visual Edit SHALL NOT use heavy poster chrome (large uniform padding, rounded bordered box, and a sudden height jump) for those remaining islands. Empty ATX headings and empty list items are not remaining islands; they follow `Empty ATX headings and empty list items stay rendered`.

#### Scenario: Residual unsupported gap is not a padded source card
- **WHEN** Visual Edit must present a residual unsupported gap that is not an empty heading or empty list item
- **THEN** the gap remains source-backed and editable
- **AND** it does not use the previous heavy padded bordered source-island card

#### Scenario: Front matter and unclosed fences stay source-backed
- **WHEN** the document contains YAML front matter or an unclosed fenced code block
- **THEN** Visual Edit still presents an exact source-backed editing affordance for that construct
- **AND** the affordance uses the lightweight island chrome rather than a large padded bordered card
- **AND** the construct remains a WYSIWYG coverage-roadmap gap until a later change closes it

### Requirement: GFM alerts SHALL render as styled callouts
Split Preview, Read mode, and Visual Edit SHALL present a GFM alert (a blockquote opening with `[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, or `[!CAUTION]`) as a callout distinct from a plain blockquote. The callout SHALL use the alert kind's accent color for its left border, SHALL tint its background with that accent color, and SHALL show a title row with the kind's icon and its label (Note, Tip, Important, Warning, Caution). Each kind SHALL have a distinct accent color and icon, readable on light and dark themes. Plain blockquotes and blockquotes with unrecognized markers SHALL keep their existing presentation. In Split Preview and Read mode, activating the callout title row SHALL fold the alert body so only the title row remains, and activating it again SHALL unfold it. Fold state SHALL be view-only and SHALL NOT persist across launches. In Visual Edit, alerts SHALL NOT fold, and the whole quote group (title row and body rows) SHALL carry the kind's accent border and tint while the existing marker-line reveal behavior is unchanged. Styling and folding SHALL NOT mutate document text, dirty state, undo history, document version, or derived Markdown caches.

#### Scenario: Preview renders an alert as a callout card
- **WHEN** a document containing `> [!WARNING]` followed by quoted body text is shown in Split Preview or Read mode
- **THEN** the alert renders with the Warning accent left border, a Warning-tinted background, and a title row with the Warning icon and the label "Warning"
- **AND** the body text renders inside the card below the title row

#### Scenario: Each alert kind has its own color and icon
- **WHEN** a document contains one alert of each of the five kinds
- **THEN** each callout shows a different accent color and a different icon

#### Scenario: Plain blockquotes are unchanged
- **WHEN** a document contains a plain blockquote, or a blockquote whose first line is an unrecognized marker such as `[!CUSTOM]` or `[!NOTE]-`
- **THEN** it renders with the existing blockquote presentation and no callout title row

#### Scenario: Folding an alert in Read mode
- **WHEN** the user activates the title row of an alert in Split Preview or Read mode
- **THEN** the alert body is hidden and only the title row remains
- **AND** activating the title row again shows the body
- **AND** the document text, version, dirty state, and undo history are unchanged

#### Scenario: Visual Edit alert groups carry the kind accent
- **WHEN** a GFM alert is shown in Visual Edit
- **THEN** its title row shows the kind icon next to the label
- **AND** the title row and every body row of that quote group use the kind's accent border and background tint
- **AND** focusing the title row still reveals the authored marker line for editing, and the alert does not fold

### Requirement: Visual Edit SHALL edit indented and unclosed code blocks as code
Visual Edit SHALL present an indented code block as a rendered code block with a payload editor, the same as a fenced code block, instead of a raw-source island. Each body line's code-block indentation (four spaces or one tab) SHALL remain in the canonical source and SHALL NOT be displayed. Pressing Enter in, or pasting multi-line text into, an indented code payload SHALL prefix each new line with the block's indentation unit (a tab when the block already indents with tabs, otherwise four spaces), so that the new lines remain in the same code block. Indented code SHALL NOT offer an editable language label, and transforming an indented code block into another block type SHALL use its body without the indentation. A fenced code block that has no valid closing fence before its block ends (an unclosed or malformed fence) SHALL keep its payload editor and language label: the payload SHALL extend to the end of the block, and typing a closing fence SHALL be ordinary payload editing. Each edit SHALL be one source mutation through the existing history and dirty-state path.

#### Scenario: Indented code renders with hidden indentation
- **WHEN** a document contains a paragraph followed by an indented code block whose lines are indented four spaces, and Visual Edit is active
- **THEN** the block renders as a highlighted code block whose text shows the code lines without their leading four spaces
- **AND** the canonical source still contains the indentation

#### Scenario: Enter keeps new lines in the indented code block
- **WHEN** the caret is at the end of an indented code line and the user presses Enter and types text
- **THEN** the new source line starts with the block's indentation followed by the typed text
- **AND** the document still contains a single code block containing the new line

#### Scenario: Pasting multiple lines into indented code
- **WHEN** the user pastes text containing line breaks into an indented code payload
- **THEN** every pasted line after the first starts with the block's indentation in the source

#### Scenario: Unclosed fence keeps a payload editor
- **WHEN** a document ends with a fenced code block that has an opening fence such as ```` ```rust ```` and no closing fence
- **THEN** Visual Edit renders it as a code block with the `rust` language label and an editable payload that runs to the end of the block
- **AND** it does not render as a raw-source island

#### Scenario: Malformed closing line stays payload
- **WHEN** a fenced code block's would-be closing line carries extra text after the fence (for example ```` ``` not-a-close ````)
- **THEN** that line is part of the editable payload, matching CommonMark, and the block keeps its payload editor

### Requirement: Definition lists SHALL render in preview, Read, and Visual Edit
The Markdown parser SHALL recognize definition lists: a term line followed by one or more definitions, each opened by a `:` marker at the start of a line. Split Preview and Read mode SHALL render each term in bold and each definition indented below it. Inline formatting inside terms and definitions SHALL render as in paragraphs. A definition that spans several paragraphs SHALL render as one definition with a line break between its paragraphs. A non-paragraph block nested in a definition (for example a list or code block) SHALL end that definition's own text and render as an ordinary block after it. Visual Edit SHALL render terms and definitions the same way, with the `:` marker hidden as a block prefix that is revealed when the caret enters the definition. Terms and definitions SHALL edit as ordinary source-backed inline text with exact caret mapping and one source mutation per edit. Definition lists inside a blockquote SHALL render inside the quote. Every source byte of a definition list SHALL have exactly one visual owner.

A complete, recognized emoji shortcode at a potential definition marker position SHALL remain inline emoji content, including consecutive shortcode lines and indented or quoted contexts. An explicit definition marker followed by whitespace and an emoji token SHALL remain a definition containing that emoji.

#### Scenario: Term and definition render in preview
- **WHEN** a document contains `Apple` followed by `: Red fruit` and is shown in Split Preview or Read mode
- **THEN** "Apple" renders in bold and "Red fruit" renders indented below it
- **AND** the `:` marker is not shown

#### Scenario: Several definitions and terms
- **WHEN** a term has two `:` definitions and is followed by a second term with its own definition
- **THEN** each term renders once and each definition renders as its own indented row below its term

#### Scenario: Loose multi-paragraph definition
- **WHEN** a definition is followed by an indented continuation paragraph
- **THEN** both paragraphs render inside the same definition, separated by a line break

#### Scenario: Visual Edit hides and reveals the marker
- **WHEN** a definition list is shown in Visual Edit and the caret is outside the definition
- **THEN** the definition renders indented without its `:` marker
- **AND** moving the caret into the definition reveals the authored marker for editing
- **AND** typing inside the definition edits exactly that source text

#### Scenario: Nested block in a definition
- **WHEN** a definition contains a nested list
- **THEN** the definition row owns only the bytes before the list, and the list renders as an ordinary list after it

#### Scenario: Emoji names do not become definition bodies
- **WHEN** consecutive lines begin with recognized tokens such as `:book:` and `:bug:`
- **THEN** those complete tokens render as emoji without treating their first colon as a definition marker
- **AND** a genuine `: definition` marker continues to define a term

### Requirement: GFM alerts SHALL accept a custom title after the marker
A blockquote whose first line is a GFM alert marker (`[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, or `[!CAUTION]`, case-insensitive) followed by whitespace and non-empty title text SHALL be treated as an alert of that kind with that title. The title row SHALL show the title text, as rendered plain text without inline Markdown markers, in place of the default kind label. Every other aspect of the alert's presentation SHALL be the same as for an untitled alert of that kind. The marker line SHALL NOT be rendered as part of the alert body, and the body SHALL start with the quote's next line. A titled alert with no further lines SHALL render only its title row. In Visual Edit, the marker line, including the title, SHALL be owned by the callout title row, SHALL render the title when unfocused, and SHALL reveal the exact authored line when the caret enters it. Editing that line SHALL be one source mutation through the existing history path. Lines whose marker type is not one of the five kinds, or whose marker is not followed by whitespace, SHALL keep rendering as plain blockquote text.

#### Scenario: Titled alert renders its title
- **WHEN** a document contains `> [!NOTE] 注意` followed by `> 经过了前 6 章的准备。` and is shown in Split Preview or Read mode
- **THEN** it renders as a Note callout whose title row reads "注意"
- **AND** the body shows only "经过了前 6 章的准备。", without the `[!NOTE] 注意` line

#### Scenario: Marker case does not matter
- **WHEN** the first line is `> [!warning] Mind the gap`
- **THEN** it renders as a Warning callout titled "Mind the gap"

#### Scenario: Title-only alert
- **WHEN** a blockquote consists only of `> [!TIP] Remember this`
- **THEN** it renders as a Tip callout with the title row "Remember this" and no body

#### Scenario: Visual Edit reveals the titled marker line
- **WHEN** a titled alert is shown in Visual Edit and the caret is outside its first line
- **THEN** the title row shows the custom title with the kind's icon and accent
- **AND** moving the caret into the title row reveals the exact authored line `> [!NOTE] 注意`
- **AND** the body rows still render as quoted content below it

#### Scenario: Non-alert markers stay literal
- **WHEN** the first line is `> [!CUSTOM] Title` or `> [!NOTE]Title`
- **THEN** the quote renders as a plain blockquote with that line as text

### Requirement: Stable visual inline editing
Visual Edit SHALL offer Keep inline syntax hidden, defaulting to off. While it is off, caret and selection entry SHALL continue to splice the smallest proven inline syntax group into the line. While it is on, caret movement, selection, and an IME marked range SHALL NOT splice a non-empty inline reveal group into the paragraph flow. Visible prose, styled runs, link labels, and rendered atoms SHALL keep the same line breaks they have when unfocused. `MarkdownDocument.text` SHALL remain the only editable representation. Toggling the preference, or opening and dismissing an off-flow editor without confirming it, SHALL NOT change document text, document version, dirty state, undo history, or derived Markdown caches.

An inline group whose visible text is empty and that contains the caret or the IME marked range SHALL still be revealed, so a freshly auto-paired delimiter remains visible until it has visible content.

While the preference is on, non-visible source SHALL be edited only through surfaces that do not participate in line breaking:

- An inline Markdown link or a simple HTML anchor (`<a>` with only `href` and an optional `title`, text content, and no nested tags) SHALL open the link editor from the Insert Link command or the link icon in the context menu opened on its rendered label. A reference-style link, an angle-bracket autolink, or another exactly mapped anchor whose form requires its full authored syntax SHALL open the exact-token editor from the context-menu link icon. Arrowing through a link or clicking its label SHALL place the caret and SHALL keep the link editor closed. Holding the platform secondary modifier and clicking the label SHALL open the resolved destination. Link labels SHALL render without trailing action icons. Confirming a Markdown link SHALL write one Markdown link. Confirming a simple HTML anchor SHALL write an HTML anchor of the same shape and SHALL NOT rewrite it as Markdown.
- Inline math SHALL stay a rendered atom. A pointer click on that atom SHALL open a floating payload editor for the delimiter-free formula. Confirming SHALL replace the payload inside the existing delimiters as one source edit. A pointer click outside that editor SHALL dismiss it without changing document text or version.
- An escape, a decoded entity, an emoji shortcode, a `<br>`, or any other supported inline-HTML element that is not a simple anchor SHALL stay rendered. A pointer click on that atom SHALL open a floating editor containing the exact authored token. Confirming SHALL replace that exact source range. A pointer click outside that editor SHALL dismiss it without changing document text or version. Backspace or Delete on an escape, entity, emoji shortcode, or `<br>` atom SHALL remove the whole authored token in one source edit.
- Emphasis, strong, strikethrough, inline code, highlight, superscript, and subscript SHALL stay styled. Their visible characters SHALL remain editable through the display-to-source mapping. Adding or removing their markers SHALL stay on the existing format commands.
- Inline images SHALL NOT splice their tag or `![...](...)` source into the line on caret entry. The existing image source toggle SHALL remain the control that shows that source.

Heading prefixes, blockquote markers, callout title lines, TOC tokens, code fences, display and fenced math, diagrams, tables, front matter, and HTML blocks SHALL keep their existing reveal and editor behavior while the preference is on. Source, Split, and Read modes SHALL be unchanged.

#### Scenario: Preference off still reveals the active inline group
- **WHEN** Keep inline syntax hidden is off and the caret enters `**bold**` in a Visual Edit paragraph
- **THEN** the complete `**bold**` source is shown in the line
- **AND** the rest of the paragraph stays rendered

#### Scenario: Preference on keeps a styled run from changing line breaks
- **WHEN** Keep inline syntax hidden is on and the caret enters strong, emphasis, strikethrough, or inline-code content
- **THEN** the markers stay hidden and the run keeps its visual style
- **AND** the paragraph's line breaks match the unfocused rendering
- **AND** document version and derived Markdown caches stay unchanged

#### Scenario: Preference on keeps an HTML anchor from wrapping the line
- **WHEN** Keep inline syntax hidden is on and the caret enters the label of an inline `<a href="…">` on a line of several such anchors
- **THEN** the label stays rendered without the surrounding tag or destination in the line
- **AND** the other anchors on that line stay on the same line

#### Scenario: Arrowing through a link does not open the editor
- **WHEN** Keep inline syntax hidden is on and the user moves the caret through a rendered link label with the keyboard
- **THEN** the link editor stays closed
- **AND** the link syntax stays out of the line

#### Scenario: Primary click places the caret in a rendered link
- **WHEN** Keep inline syntax hidden is on and the user clicks a rendered link label without modifiers
- **THEN** the caret moves to the label and the link editor stays closed

#### Scenario: Explicit edit opens the link editor for a simple HTML anchor
- **WHEN** Keep inline syntax hidden is on and the user activates the link icon in the context menu opened on the rendered label of `<a href="guide.md" title="Guide">Guide</a>`
- **THEN** the link editor shows the label `Guide`, the URL `guide.md`, and the title `Guide`
- **AND** confirming without changes leaves the authored HTML bytes unchanged

#### Scenario: Right-click editing targets the rendered link under the pointer
- **WHEN** the user right-clicks a rendered link label and activates the link icon with Keep inline syntax hidden on
- **THEN** the editor opens the clicked link even if the document caret or selection is elsewhere
- **AND** the selection, document version, and derived cache remain unchanged until the user applies an edit

#### Scenario: A reference-style link uses the exact-token editor
- **WHEN** the user activates the context-menu link icon on the rendered label of `[Guide][docs]` with Keep inline syntax hidden on
- **THEN** the draft contains the complete `[Guide][docs]` use and leaves the shared definition untouched

#### Scenario: Confirming a simple HTML anchor preserves HTML
- **WHEN** the user changes that anchor's URL in the link editor and confirms
- **THEN** the source range is replaced by an HTML anchor with the new URL, the same label, and the same title
- **AND** the replacement is not a Markdown `[label](url)` link
- **AND** one Undo restores the previous anchor bytes

#### Scenario: A nested HTML anchor uses the exact-token editor
- **WHEN** Keep inline syntax hidden is on and the user activates editing on `<a href="https://example.com"><img src="b.png" alt="B"></a>`
- **THEN** the editor presents the complete authored tag slice
- **AND** confirming a changed slice replaces only that range
- **AND** canceling leaves the slice byte-for-byte unchanged

#### Scenario: Clicking inline math opens the payload editor off the line
- **WHEN** Keep inline syntax hidden is on and the user clicks a rendered inline formula
- **THEN** the formula remains rendered in the paragraph
- **AND** a floating editor shows the delimiter-free payload
- **AND** confirming replaces the payload inside the existing `$` delimiters as one source edit

#### Scenario: Empty auto-pair stays visible
- **WHEN** Keep inline syntax hidden is on and Markdown auto-pair inserts an empty `**` pair with the caret between the markers
- **THEN** those markers are visible until the group has visible text
- **AND** after the user types a visible character, the markers leave the line and the character stays styled

#### Scenario: Deleting a decoded entity removes the whole token
- **WHEN** Keep inline syntax hidden is on and the caret is on a rendered `&amp;` atom and the user presses Backspace or Delete
- **THEN** the complete authored `&amp;` token is removed in one source edit
- **AND** surrounding prose stays rendered

#### Scenario: IME inside styled text does not splice markers
- **WHEN** Keep inline syntax hidden is on and an IME composition updates a marked range inside non-empty strong text
- **THEN** the strong markers stay out of the line
- **AND** the marked range is painted on the rendered text
- **AND** committing the composition is one undoable source edit

#### Scenario: Heading prefix reveal is unchanged
- **WHEN** Keep inline syntax hidden is on and the caret is at the end of an ATX heading prefix
- **THEN** the heading prefix is still revealed with the title
- **AND** a caret inside the title, outside the prefix, still hides the prefix

#### Scenario: Image source toggle still shows image source
- **WHEN** Keep inline syntax hidden is on and the caret enters an inline image
- **THEN** the image source is not spliced into the surrounding prose
- **AND** the existing image source toggle can still show the authored image span

### Requirement: Incremental basic statistics for range edits
The document SHALL update populated character, word, text-line and logical-line counters from the replaced span and bounded adjacent context after a validated range edit. Results SHALL equal a full recomputation, including Unicode whitespace and trailing newline semantics. Cold caches and whole-document replacements SHALL retain the existing lazy invalidation behavior.

#### Scenario: Japanese composition and local edits
- **WHEN** a validated range edit inserts, replaces or removes Japanese text, Unicode whitespace, emoji, CR or LF
- **THEN** cached counters equal full recomputation without changing the canonical text
- **AND** Visual Edit, IME and mutation validation continue through their existing code paths

### Requirement: Visual Edit shapes ordinary linked prose
Visual Edit SHALL lay out ordinary URL and heading link prose through the source-backed shaped text surface when the block has no rendered atom, script alignment, authored HTML break, or footnote navigation tooltip requiring mixed layout. The shaped label SHALL retain source-mapped caret placement, editing, and secondary-modifier navigation.

#### Scenario: Japanese linked list wraps with its marker
- **WHEN** a Visual Edit list item contains Japanese prose and an ordinary inline URL or heading link
- **THEN** the text wraps at the available width on shaped text lines aligned with the list marker
- **AND** clicking the label places the caret in its mapped source range
- **AND** secondary-modifier clicking the label activates its destination

### Requirement: Baseline text navigation and selection
The editor SHALL provide Unicode-aware previous/next-word movement and deletion, Shift+Home/End selection, PageUp/PageDown navigation, and progressive Select All from the current exact text block to the whole document. Word rules SHALL ignore whitespace-only segments, preserve valid UTF-8 boundaries, and avoid scanning unrelated document lines. These commands SHALL use the existing canonical selection and mutation paths, with one undoable mutation for word deletion. Source paragraph selection SHALL recognize blank separators with LF and CRLF while preserving the original source offsets.

#### Scenario: Word movement and deletion
- **WHEN** the user invokes previous/next-word movement or deletion in editable text
- **THEN** the caret or deleted range follows Unicode word boundaries while ignoring whitespace-only segments
- **AND** ASCII, CJK, punctuation, emoji, combining characters, and CRLF remain valid UTF-8 without corruption
- **AND** one Undo restores a word deletion and its selection

#### Scenario: Progressive Select All
- **WHEN** the user invokes Select All without already selecting the current block's exact editable content
- **THEN** that content is selected without including a structural prefix when a narrower payload range exists
- **WHEN** the user invokes Select All again with that exact content selected
- **THEN** the complete document is selected

#### Scenario: Source paragraph selection in a CRLF document
- **WHEN** the user invokes Select All from a collapsed caret inside one of several CRLF-separated paragraphs
- **THEN** the first invocation selects only the containing paragraph
- **AND** replacement edits only that paragraph and Undo restores the original bytes

### Requirement: Mouse block selection and ordinary editor context menu
Source SHALL support double-click word selection and triple-click current-block selection, and Visual Edit SHALL support triple-click current-block selection. The editor SHALL provide an ordinary context menu offering Cut, Copy, Paste and Select All, using existing command paths and appropriate availability for the current selection. In Visual Edit it SHALL additionally offer selection Delete and share compact presentation with block commands while using a combined catalog of block, selection and applicable table commands. Visual Edit Copy, Cut and Delete SHALL operate only on the captured selected text or structured content, including partial paragraphs, cross-block ranges and table-cell selections; they SHALL be disabled when nothing is selected. Paste SHALL replace the current captured selection or insert at the exact mouse location for pointer invocation or the current caret for keyboard invocation, without expanding to a block or falling back to its content end. Supported inline formatting and Link/Formula/Image settings SHALL target the current exact selection, or exact mouse/caret position when there is no selection; supported inline formats SHALL include Bold, Italic, Inline Code, Strikethrough and Link; unsupported contexts SHALL disable those actions. With Keep inline syntax hidden on, right-clicking a rendered link label SHALL make the menu's link icon edit that link. The other formatting and insertion actions SHALL use their existing targets. Whole-block transforms, duplication, movement, Add Below and explicitly labeled Delete Block SHALL also remain reachable in the context menu and SHALL target the clicked block. Generic Copy/Cut/Paste/Delete Selection SHALL retain fine editing semantics. Opening or dismissing the menu SHALL NOT mutate document text, version, history, selection, or derived caches. Visual Edit activation SHALL reject changed document identity/version or selection and SHALL use the document selection even if another input field retains focus.

#### Scenario: Double and triple click
- **WHEN** the user double-clicks Source text or triple-clicks a Source or Visual text block
- **THEN** the word or exact editable block content is selected through the canonical selection path

#### Scenario: Context menu editing
- **WHEN** the user opens the editor context menu and invokes an enabled editing action
- **THEN** the existing Cut, Copy, Paste, Delete or Select All command runs with its established source and undo behavior
- **AND** unrelated menu lifecycle changes leave the document unchanged

#### Scenario: Copy and cut only selected text
- **WHEN** part of a paragraph or a range across paragraphs is selected and Copy or Cut is invoked from the right-click menu on any eligible row
- **THEN** only that selected text/content is copied to the clipboard
- **AND** Cut removes only the selection, preserves surrounding bytes and line endings, and one Undo restores source and selection

#### Scenario: Selection deletion and paste
- **WHEN** Delete or Paste is invoked from the editing menu with a non-empty selection
- **THEN** only the selected text/content is removed or replaced
- **AND** the clicked block is not implicitly selected or removed, and one Undo restores the prior source and selection

#### Scenario: Caret-only editing menu
- **WHEN** the editing menu opens with no text/content selection
- **THEN** Copy, Cut and selection Delete are disabled while Paste inserts at the captured mouse position or keyboard caret
- **AND** no ordinary clipboard or deletion action substitutes the clicked block

#### Scenario: Changed context is rejected
- **WHEN** document identity/version, the text selection or structured selection differs from the menu's captured context
- **THEN** activation closes the menu without changing source or clipboard

#### Scenario: Block and fine editing commands coexist
- **WHEN** text in one block is selected and the user right-clicks another eligible block
- **THEN** heading/text/list/code/divider/table transforms, block movement and Delete Block remain reachable for the clicked block
- **AND** Copy, Cut, Paste and supported inline formats still affect only the preserved selection, with the context-menu link editing behavior specified in `Stable visual inline editing`

#### Scenario: Pointer targeting with a collapsed selection
- **WHEN** the user right-clicks an exact text location different from the current caret with no active content selection
- **THEN** Paste and supported inline-format/settings actions target that captured mouse location
- **AND** opening/canceling preserves source, selection, version, history and cache identity

#### Scenario: Strikethrough edits only the selected content
- **WHEN** Strikethrough is invoked for an exactly mapped prose or single-cell text selection
- **THEN** the selected source is wrapped or unwrapped with double tildes as one undoable mutation
- **AND** surrounding text, cell delimiters and unrelated block structure remain unchanged

#### Scenario: Table cell click dismisses menus
- **WHEN** a block or table-axis menu is open and the user left-clicks table cell text or padding, including the same cell
- **THEN** the menu closes and the cell's normal caret/selection behavior proceeds
- **AND** dismissal itself does not mutate source, version, history or derived caches

#### Scenario: New Tab with an open context menu
- **WHEN** a document context menu is open and the user invokes New Tab, including Ctrl+Shift+N
- **THEN** the new tab becomes active, the previous document's menus are dismissed and the application remains running
- **AND** the original document's content and undo history remain intact

#### Scenario: Document transition and stale rendering
- **WHEN** a document is opened, replaced, switched, closed, changed into an image tab, or a previously captured menu target is otherwise stale at render time
- **THEN** document-bound menus are cleared or omitted without panicking or accessing image tabs as documents
- **AND** stale actions cannot affect the newly active document

### Requirement: Structural collapsed-list indentation
In Visual Edit, a collapsed selection in a list item SHALL use Tab/Shift+Tab for exact source-backed indentation/outdentation when the transition is structurally legal. Unsupported transitions SHALL leave source unchanged. Collapsed text outside a list SHALL retain literal four-space insertion where already supported.

#### Scenario: Legal list indentation is one mutation
- **WHEN** a collapsed-list item can legally indent or outdent and the user invokes the corresponding action
- **THEN** the existing line-indentation helper applies one exact source mutation and selection update
- **AND** one Undo restores the prior list source

#### Scenario: Illegal transition is inert
- **WHEN** a list item has no legal target for the requested transition
- **THEN** no source or selection mutation occurs

### Requirement: Context-sensitive inline input conversion
Auto-pairing SHALL repair the exact auto-paired `**` + Space sequence at a legal unordered-list start into `* ` in the same canonical edit as the typed Space. Immediately after an HTTP(S) or `www.` token, typed whitespace SHALL serialize one Markdown link with a normalized destination. Conversion SHALL NOT run during IME composition or inside code, math, diagram, front-matter, HTML, or other restricted source fields. The shared input rules SHALL keep inspections and edits within valid UTF-8 boundaries.

#### Scenario: Bullet marker after auto-pair
- **WHEN** auto-pairing produced `**` at a legal block start and the user types Space between the markers
- **THEN** the source becomes `* ` with the caret after the Space
- **AND** the complete change is one undoable canonical edit

#### Scenario: Space before inline asterisks after a multibyte character
- **WHEN** the user types Space at an inline boundary such as `传统|**微凸点**`, where `|` is the caret immediately after a multibyte prose character, in Visual Edit or the Markdown source editor with auto-pair enabled
- **THEN** the editor inserts one literal Space at the caret and places the caret after it
- **AND** the existing text and delimiters remain intact
- **AND** one Undo restores the previous source and caret

#### Scenario: URL becomes a link
- **WHEN** the user types whitespace after a recognized URL token in unrestricted prose
- **THEN** the token becomes `[token](destination)`, with `https://` prepended to a `www.` destination
- **AND** the caret moves after the link and the change uses one undoable source mutation

#### Scenario: Restricted context stays literal
- **WHEN** the same input occurs during IME composition or in a restricted source field
- **THEN** no pairing repair or URL conversion occurs

#### Scenario: Literal whitespace inside source payloads
- **WHEN** an author types a URL and then a separate space inside fenced code, math, or a diagram in Source or Split Preview
- **THEN** the source retains the literal URL and trailing space
- **AND** the same input in ordinary prose still creates one Markdown link

### Requirement: Slash trigger recognizes ASCII and Chinese markers
Slash-command recognition SHALL accept `/` or `、` after line start or whitespace, require a whitespace-free query bounded by the caret, and reject URL-like or otherwise non-command prefixes and path syntax in the query. Content after the caret and LF or CRLF line endings SHALL NOT participate in query validation. Eligible Visual Edit contexts SHALL include editable prose, heading, list, quote, and blank-line blocks. Code, diagram, math, table-cell, HTML, image-source, front-matter, and other structured source fields SHALL retain literal slash input without opening this palette. Recognition SHALL remain disabled during IME composition and non-empty selections. Confirmation SHALL replace the complete marker and query through the existing exact block edit path.

#### Scenario: Chinese marker opens an equivalent query
- **WHEN** the user types `、hea` after line start or whitespace in Visual Edit
- **THEN** the same filtered heading commands and stale-target validation apply as for `/hea`

#### Scenario: URL is not a slash query
- **WHEN** the caret follows a URL-like prefix containing `://`
- **THEN** no slash query is created

#### Scenario: Windows line endings do not block commands
- **WHEN** the user types `/` or `、h2` on an eligible line terminated by CRLF
- **THEN** the palette opens and filters just as it does with LF
- **AND** confirmation preserves the CRLF bytes

#### Scenario: Structured payload keeps literal slash input
- **WHEN** the user types `/` at the beginning of a code, math, diagram, HTML, image, front-matter, or table-cell source field
- **THEN** the slash remains literal and the block palette stays closed

### Requirement: Anchored automatic Visual selection toolbar
When Visual Edit owns a non-empty selection accepted by the existing exact selection-format target, the editor SHALL offer a compact automatic toolbar for Bold, Italic, Inline Code, and Link near the selection-owning block. The toolbar SHALL prefer placement above that block and flip below when necessary. It SHALL be hidden while dragging, after a document mutation until selection changes, and whenever an incompatible overlay is active. Existing context-menu formatting actions SHALL remain available. Every toolbar action SHALL revalidate document version, exact selected range, and block identity before dispatch and SHALL use the existing canonical command path.

#### Scenario: Selection shows nearby formatting
- **WHEN** the user finishes selecting exactly mapped Visual prose
- **THEN** Bold, Italic, Inline Code, and Link appear near the selection-owning block without changing document layout or state
- **AND** invoking an action performs the same single source-backed mutation as the corresponding context-menu action

#### Scenario: Toolbar lifecycle is non-mutating and stale-safe
- **WHEN** the toolbar appears, is positioned, or is dismissed without a command
- **THEN** document text, selection, version, dirty state, history, and derived cache identity remain unchanged
- **WHEN** the captured selection becomes stale before activation
- **THEN** no formatting mutation occurs

### Requirement: Document overlays anchor to their source interaction
Slash commands and document link, inline-math, and raw-token editors SHALL resolve an anchor from painted caret bounds, the source-owning VisualBlock bounds, or Visual input bounds in that order. Slash and inline editors SHALL open near the lower-left of the resolved source anchor. Non-document preference editors MAY use a bounded fallback. Anchoring SHALL NOT insert layout space or modify canonical document state.

#### Scenario: Slash follows the active query
- **WHEN** the user opens or filters a slash query in a painted Visual row
- **THEN** the palette appears near that row rather than at a fixed unrelated window position
- **AND** keyboard and pointer commands retain their existing exact behavior

#### Scenario: Inline editor follows its source target
- **WHEN** the user opens a document link, inline-math, or raw-token editor
- **THEN** the editor appears near its source interaction and uses the active theme palette
- **AND** canceling or dismissing it leaves document source and selection unchanged

### Requirement: Input suppresses transient block chrome
A canonical document change SHALL suppress hover/focus Visual block grips until subsequent pointer movement over the Visual surface. Suppression and re-arming SHALL be presentation-only and SHALL NOT change source, selection, version, history, or derived caches.

#### Scenario: Continuous input reduces visual noise
- **WHEN** the user types in a Visual block
- **THEN** transient block grips remain hidden until the pointer moves over the Visual surface again
- **AND** all block operations remain available through existing keyboard and context-menu paths

### Requirement: Explicit structured Visual Edit selection
Visual Edit SHALL distinguish text, contiguous source-block and rectangular GFM cell selections. Structured selections SHALL be isolated per tab, carry the document version and exact block identity, and be rejected when stale. Escape SHALL enter current-block selection from text and return to text from a structured selection. Shift with block navigation or block/cell pointer selection SHALL extend the corresponding selection. Ordinary text navigation, input and mode changes SHALL exit structured selection without changing document text merely to select content.

#### Scenario: Select and extend source blocks
- **WHEN** the user enters block selection and extends to an adjacent block
- **THEN** both complete source units are visibly selected, including owned nested descendants
- **AND** no document version or history entry is created

#### Scenario: Stale selection is not applied
- **WHEN** source changes after a structured selection target was captured
- **THEN** its destructive command is rejected or the selection is cleared without guessing ranges

### Requirement: Structured commands use one checked edit transaction
Copy, delete and move of a selected block range SHALL resolve the same complete canonical source units. Successful deletion or movement SHALL be one versioned mutation and one undo entry, preserve unrelated bytes and line endings, and provide an exact resulting text selection. A rejected transaction MUST NOT create an undo entry or change selection.

#### Scenario: Delete several blocks and undo
- **WHEN** a valid multi-block selection is deleted
- **THEN** its complete source units are removed once and one Undo restores exact source and prior selection

### Requirement: Structured copy publishes portable clipboard formats
Copy of selected visual blocks or cells SHALL publish Unicode visible text and equivalent HTML together when supported by the platform. Explicit Markdown copy SHALL retain authored Markdown. A cell rectangle SHALL copy a tab/newline matrix and HTML table. Copy alone MUST NOT mutate source, version, history or cache identity.

#### Scenario: Copy selected visual blocks
- **WHEN** the user copies selected formatted blocks
- **THEN** plain-text consumers receive readable text and HTML consumers receive formatting from the same selected source

#### Scenario: Copy a cell rectangle
- **WHEN** a rectangular cell selection is copied
- **THEN** its selected cells appear in row/column order in TSV and an HTML table

#### Scenario: Windows native clipboard retains both formats
- **WHEN** selected formatted blocks are copied on Windows
- **THEN** the native clipboard contains Unicode text and HTML Format with UTF-8 byte-correct fragment offsets
- **AND** brief clipboard contention is handled with bounded retries and native allocations transfer ownership only on successful publication

#### Scenario: macOS and Linux advertise the rich representation
- **WHEN** a text clipboard item carries HTML on macOS, X11 or Wayland
- **THEN** the existing native transport publishes `public.html` or `text/html` alongside the plain-text representation
- **AND** replacing it with an ordinary text-only copy does not retain stale HTML

### Requirement: Exact container splitting preserves surrounding content
Turning an exactly mapped quoted leaf into ordinary text SHALL remove only its own quote prefixes, separate preceding and following quoted content into valid containers, and preserve unrelated authored text and line endings. Complete nested list indentation/outdent commands SHALL update every owned source line together. Each successful operation SHALL be one checked undoable edit; ambiguous or stale mappings SHALL remain unchanged.

#### Scenario: Extract a middle quote paragraph
- **WHEN** the user turns the middle paragraph of a multi-paragraph quote into text
- **THEN** the preceding quote, unquoted paragraph and following quote are separate containers with their original payloads
- **AND** one Undo restores the exact original quote source

#### Scenario: Outdent a list subtree
- **WHEN** the user outdents a nested list parent with descendants
- **THEN** the whole subtree loses one legal indentation level and retains its internal nesting

### Requirement: Windows text input has a queued frame path
On Windows, accepted character and composition input and consumed keyboard actions SHALL request a coalesced UI-thread frame without relying exclusively on low-priority `WM_PAINT` delivery. The input callback SHALL finish before that queued frame runs. The existing dirty-frame check and regular paint/vsync path SHALL remain active, and an idle window SHALL not gain a redraw loop.

#### Scenario: Continuous input does not wait exclusively for paint messages
- **WHEN** native character input changes an editor while other messages keep the Windows queue busy
- **THEN** a posted application frame request gives the accepted edit an additional path to render
- **AND** the source, selection, undo and IME lifecycle remain unchanged

#### Scenario: Burst requests remain bounded and recover from post failure
- **WHEN** several input callbacks request a frame before one has been handled
- **THEN** at most one input-frame message is pending for that window
- **AND** a failed post leaves the next request able to retry
- **AND** consuming the message before drawing permits a later request generated during the frame

### Requirement: Visual Edit history preserves the editing viewport
Undo and Redo in Visual Edit SHALL preserve the current visible editing location when the restored caret remains visible. History restoration SHALL NOT reset the document viewport to its beginning. If the restored caret is outside the viewport, the editor SHALL reveal it with bounded scrolling. These behaviors SHALL apply to both full and compact history entries while preserving exact source/selection restoration, monotonic document versions, and per-version derived caches.

#### Scenario: Undo and redo a visible text edit
- **WHEN** the user edits text in a scrolled Visual Edit document and invokes Undo or Redo
- **THEN** source and selection are restored and the same surrounding content stays at the same viewport position when layout permits
- **AND** the restored caret is visible without jumping to the document beginning

#### Scenario: Restore a caret outside the current viewport
- **WHEN** Undo or Redo restores a caret outside the currently visible document region
- **THEN** the viewport moves enough to reveal that caret rather than resetting to the document beginning

### Requirement: Visual Edit text selection exposes context-menu Copy
The Visual Edit context menu SHALL expose a localized Copy command for a non-empty canonical text selection, including selections across blocks. Copy SHALL write the same text as the existing editor Copy shortcut and dismiss the menu without changing source, selection, document version, dirty state, history, derived cache identity, or document scroll position. An empty selection SHALL NOT expose an enabled selection Copy command.

#### Scenario: Copy a selection with the pointer
- **WHEN** the user selects Visual Edit text, right-clicks a block, and chooses Copy
- **THEN** the clipboard receives the selected text and the context menu closes
- **AND** document state, selection and viewport remain unchanged

#### Scenario: Copy a selection across blocks
- **WHEN** a Visual Edit selection spans multiple blocks and the context menu opens
- **THEN** Copy remains available even when inline formatting is unavailable for that selection

#### Scenario: Empty selection
- **WHEN** the Visual Edit context menu opens with an empty text selection
- **THEN** it does not expose an enabled selection Copy command

### Requirement: Automatic slash completion SHALL respect its preference

The existing Visual Edit slash-command palette and slash-trigger recognition requirements SHALL apply while the slash-command popup preference is enabled. While disabled, `/` and the equivalent `、` marker SHALL remain ordinary input and SHALL NOT open the palette, including after editing, caret movement, or rendering. Disabling the setting SHALL immediately dismiss an open slash palette and prevent pending palette actions from applying. Enabling it SHALL resume existing recognition for the current eligible query. Other formatting entry points and emoji completion SHALL retain their behavior.

#### Scenario: Literal typing while disabled
- **WHEN** the preference is disabled and the user types `/hea` or `、hea` in an otherwise eligible Visual Edit block
- **THEN** the authored text is retained and no slash-command popup opens

#### Scenario: Disable an existing palette
- **WHEN** the preference is disabled while a slash palette is open
- **THEN** the palette closes immediately and a pending palette command cannot mutate the document
- **AND** source, version, selection, dirty state, history, and derived caches remain unchanged

#### Scenario: Re-enable existing recognition
- **WHEN** the preference is enabled while the caret follows an eligible slash query
- **THEN** the existing filtered palette can appear with the same keyboard and pointer behavior

#### Scenario: Other command surfaces remain available
- **WHEN** slash completion is disabled
- **THEN** existing Format and contextual block commands and emoji completion remain available

### Requirement: Reordering SHALL preserve independent paragraph boundaries

Dragging, menu movement and structured multi-block movement SHALL preserve the boundaries of independent Markdown source units. At a new join, a missing or single terminal LF/CRLF SHALL be supplemented as needed to prevent adjacent paragraphs or independent containers from merging. Existing authored bytes and separator whitespace SHALL be preserved; intact sibling items in the same list SHALL retain their tight adjacency rather than being made loose by unconditional blank-line insertion. Complete list subtrees and quote groups SHALL remain intact. Planning SHALL reuse the document's versioned block ownership, and a successful move SHALL remain one checked source mutation with exact selection and one-step undo.

#### Scenario: A paragraph moves after a terminal paragraph
- **WHEN** the user moves a paragraph after a final paragraph ending with no newline or one LF/CRLF
- **THEN** the result parses as two independent paragraphs in the requested order
- **AND** the existing text and line endings are preserved with only necessary separator insertion

#### Scenario: A terminal paragraph moves before another paragraph
- **WHEN** a paragraph ending with one LF/CRLF is moved before an earlier paragraph
- **THEN** both remain independent paragraphs
- **AND** one Undo restores the exact original text and selection

#### Scenario: Multiple selected paragraphs move together
- **WHEN** a contiguous selection of complete source units is moved past another paragraph
- **THEN** internal selection bytes remain unchanged and the new neighboring paragraphs do not merge
- **AND** selection follows the moved range without including a newly preceding separator

#### Scenario: Tight list siblings retain their container
- **WHEN** a list item and its complete nested subtree are moved beside a sibling in the same original list container
- **THEN** the item order changes while the original tight adjacency and descendant bytes are preserved
- **AND** boundaries between containers and unrelated prose, and between independent quote groups, retain the required blank-line separation

### Requirement: Exclusive block-selection ends SHALL leave the following block inactive

A selected block range SHALL own complete canonical source units and their deterministic separators, excluding the next unselected block's structural prefix. A non-empty selection whose exclusive end equals the next block's start SHALL NOT reveal or highlight that next block's heading, list or quote markers or their following spaces solely because of that endpoint. The selected block's own markers and descendants SHALL remain part of its complete source unit for copy, delete and move. Collapsed caret editing, selection that actually intersects a marker, and IME composition SHALL retain their documented syntax-reveal behavior. Selecting or projecting a range SHALL NOT mutate source, version, history or shared derived caches.

#### Scenario: Paragraph before a heading
- **WHEN** a paragraph immediately before an H2 or H3 is selected through its grip
- **THEN** the selection ends before the following heading's `## ` or `### ` prefix
- **AND** that prefix stays hidden and unhighlighted until an independent interaction targets it

#### Scenario: Adjacent headings retain separate ownership
- **WHEN** the user selects the first of two neighboring headings
- **THEN** its own authored heading prefix remains part of the selected canonical source unit
- **AND** the following heading's prefix is excluded and is not revealed by the exclusive selection end

#### Scenario: Extended and reversed selections stop at the same boundary
- **WHEN** the user extends or reverses a multi-block selection ending immediately before an unselected heading, list or quote
- **THEN** every selected complete unit is included and the following structural prefix remains inactive
- **AND** LF/CRLF separators and multibyte text retain exact UTF-8-safe ownership

#### Scenario: A real caret or intersecting selection still reveals syntax
- **WHEN** a collapsed caret enters a heading prefix or its first content position, a non-empty selection actually overlaps its prefix, or an IME marked range intersects it
- **THEN** the corresponding prefix is revealed according to the existing editing behavior
- **AND** an empty heading or list item remains directly editable

### Requirement: Block grips SHALL provide optional compact quick settings

When automatic grip-click popups are enabled, completing an ordinary non-drag click on an eligible Visual Edit block grip SHALL select that single complete source unit and open a nearby compact quick-settings popup. It SHALL offer direct Text, H1-H6, bulleted/numbered/task list, quote, code, divider and table controls, the existing Duplicate, Move Up, Move Down and separated Delete operations, plus Copy, Cut and Add Below. It SHALL identify the current type, use localized labels or tooltips and active-theme colors, and keep disabled operations visibly unavailable. Every enabled command SHALL be reachable by pointer and keyboard. Shift-click SHALL extend a block range without opening the popup. Dragging SHALL retain complete selected-unit reordering and SHALL NOT open a click popup. Disabled automatic popups SHALL retain selection-only clicks. Opening/dismissing the popup after selection SHALL leave source, version, history, dirty state, the established selection and derived caches unchanged.

#### Scenario: Completed click opens nearby quick settings
- **WHEN** automatic popups are enabled and the user clicks and releases an eligible block grip without dragging or extending selection
- **THEN** only that complete block unit is selected and a compact popup opens near the grip within the viewport
- **AND** its enabled type controls and editing actions are reachable without being obscured by later document content

#### Scenario: Shift and drag remain selection gestures
- **WHEN** the user Shift-clicks another block grip or drags an already selected block range
- **THEN** the range extends or moves through the existing structured-selection/reordering behavior
- **AND** no automatic click popup opens during or after the gesture

#### Scenario: Copy and Cut target the clicked block
- **WHEN** the user invokes Copy or Cut from a valid grip popup
- **THEN** portable plain-text and HTML clipboard representations describe that complete source unit without content or markers from the following block
- **AND** Copy leaves the document unchanged, while Cut removes that exact unit in one checked edit and one undo step

#### Scenario: Add Below preserves the next heading
- **WHEN** the user invokes Add Below on a block immediately before a heading
- **THEN** one editable blank paragraph is inserted below the complete target unit and the caret moves there
- **AND** the following heading's prefix, unrelated source and LF/CRLF style are preserved
- **AND** one Undo restores the exact source and prior selection

#### Scenario: Dismissal and stale targets are safe
- **WHEN** the user dismisses a grip popup or its captured document version or block identity becomes stale
- **THEN** it closes without guessing a source mutation or changing the established selection merely to dismiss it
- **AND** explicit right-click and keyboard context-menu entry points remain usable

### Requirement: Context-labeled hover flyouts
Visual Edit editing menus SHALL offer separate Row and Column hover flyouts for tables, insertion for ordinary blocks and image scaling as applicable. Paragraph/heading/block formatting and whole-block actions SHALL appear directly at the top of the root menu, before selection editing, without a format flyout. Insert SHALL be the final ordinary-block root item and SHALL offer new paragraphs, H1–H5, bulleted/numbered/task lists, quotes, code blocks, dividers, tables, all five supported GFM callout kinds, display formulas, and Link/Image settings. Block insertion on non-empty targets SHALL add a new source unit after the clicked complete block without converting it or replacing unrelated selected text, preserve neighbors and line endings, place the caret inside the new payload, and create one undo entry. Inline settings SHALL retain exact selection/caret targeting. Flyouts SHALL open without clicking, remain pointer-accessible beside the root, fit the viewport by flipping/scrolling, and support keyboard Right/Enter/Left/Escape. Clipboard and inline editing SHALL preserve the captured selection scope; whole-unit commands SHALL identify their actual context in localized labels. Changing hover or selection presentation SHALL not mutate canonical source, history or per-version derivations. Stale target/page callbacks SHALL not select or execute a different action.

#### Scenario: Block controls precede editing controls
- **WHEN** an ordinary paragraph, heading or supported block context menu opens
- **THEN** its format and whole-block actions appear directly before clipboard/inline controls, with Insert last and no paragraph/block submenu
- **AND** current/disabled states and keyboard reachability are retained

#### Scenario: Context menus omit H6
- **WHEN** the user opens the block context menu or its Insert flyout
- **THEN** heading choices are limited to H1–H5 and no H6 command is shown
- **AND** existing H6 document content and other heading-formatting entry points retain their support

#### Scenario: Insert into an empty paragraph
- **WHEN** a context menu opens on an exactly mapped empty document, blank paragraph or document-end insertion row
- **THEN** the root heading is localized as Format Block and the Insert flyout's supported block, callout and inline settings actions are enabled independently of whole-block clipboard/deletion
- **AND** block insertion reuses the exact clicked/caret-owned blank line, preserves unrelated selection and neighboring content with correct LF/CRLF separators, rejects stale captures and is one undoable edit
- **AND** opening/canceling inline settings leaves source, selection, version, history and derived caches unchanged

#### Scenario: Insert a new block without converting the target
- **WHEN** a new heading, list, task, quote, code, divider, table or callout is selected from Insert
- **THEN** it is inserted after the complete clicked source unit and before the following unit with valid separators
- **AND** unrelated selection/source bytes remain intact, stale captures are rejected and one Undo restores source and selection

#### Scenario: Hover into a flyout and back
- **WHEN** the pointer enters an enabled contextual parent and then crosses to its flyout
- **THEN** the flyout opens without a click and stays actionable without dismissing or moving the root
- **AND** hovering another root control changes or closes the flyout, while an outside click or document transition dismisses the complete menu

#### Scenario: Insert a display formula from an ordinary block menu
- **WHEN** the user chooses Formula in the ordinary Visual Edit Insert flyout
- **THEN** a standalone `$$` display formula is inserted after the complete target block or at the captured empty paragraph
- **AND** the new formula's starter payload is selected in the direct block editor for immediate replacement
- **AND** the command preserves neighboring content and line endings, and one Undo restores the previous source and selection

### Requirement: Empty callout bodies remain editable
Visual Edit SHALL partition an alert's marker line and authored quoted blank body into distinct contiguous source owners, including newly inserted body-less callouts with a quoted blank line. The blank body SHALL have a visible body-height editing target. The insertion caret, ordinary body clicks and normal styled-title clicks when a body exists SHALL target the body payload after its quote prefix, so typing cannot accidentally prepend to or enter the alert marker. Such clicks SHALL not mutate source, version, history or per-version caches. Explicit keyboard/source entry into the title SHALL retain existing marker/custom-title editing. Editing body content SHALL retain alert semantics, source mappings, LF/CRLF, neighboring bytes and atomic undo/redo.

#### Scenario: Click and type into a newly inserted callout
- **WHEN** the user inserts any supported callout and then clicks its empty body or styled title and types Unicode text
- **THEN** the text is entered on the quoted body line after the intact alert marker line
- **AND** the callout remains styled, the marker cannot become `text[!NOTE]` or `[!NOTE]text`, and Undo/Redo restore the body edit independently from insertion

### Requirement: Images use properties instead of Visual Edit source toggles
Markdown images in Visual Edit SHALL remain rendered when hovered, selected, focused, failed or subject to the stable-inline preference. They SHALL NOT expose a `</>` source toggle, an Edit Source context command or a source-expansion payload surface. Image Properties SHALL edit URL/alt/title in bounded localized fields, with exact occurrence/version checks and one-step undo. Opening/canceling or confirming unchanged properties SHALL preserve source, including reference syntax. Explicit changed reference properties MAY convert only that occurrence to inline syntax, preserving definitions and other occurrences. Existing safe width/alignment/resource controls and whole-document Source mode SHALL remain available.

#### Scenario: Hover or select an image
- **WHEN** an image is hovered/selected, including a missing-file, reference or large data-URI image
- **THEN** the picture or bounded load-error presentation remains visible without raw Markdown payload or source toggle
- **AND** context Properties provides the supported edit path without constructing a raw payload projection during hover/selection

#### Scenario: Change image properties and undo
- **WHEN** the user changes supported fields in a live image Properties pane and confirms
- **THEN** only the exact captured occurrence changes as one checked undoable mutation, retaining inline width/alignment metadata
- **AND** cancellation, no-op confirmation or a stale document generation leaves canonical source and unrelated image occurrences unchanged

### Requirement: Comprehensive default Markdown example
When Markion creates its initial in-memory welcome document, it SHALL provide a structured `# Welcome to Markion` Markdown example that demonstrates the application's supported Markdown authoring syntax. The example SHALL include headings; paragraphs; emphasis, strong emphasis, strikethrough, inline code, links, and image syntax; blockquotes and thematic breaks; ordered, unordered, nested, and task lists; GFM tables; fenced code blocks; inline and display math; footnotes; the supported highlight, superscript, and subscript inline extensions; a raw HTML `<table>` that includes header cells and at least one `colspan` or `rowspan`; and other raw HTML tags that the HTML preview pipeline already renders (including emphasis/strong, a line break, a list, and `<kbd>` or equivalent). The Markdown image destination SHALL be the bundled branding raster `assets/markion.png` (or an equivalent packaged path under `assets/`) so Split Preview, Read mode, and Visual Edit can resolve the file from the application resource root without a saved document path and without a network fetch. The sample text SHALL use Markion-appropriate, self-contained language and SHALL NOT promote social-media, messaging-platform, or unrelated tool branding.

#### Scenario: Fresh document presents a broad Markdown tour
- **WHEN** the application creates its initial untitled document or replaces the last closed tab with a fresh document
- **THEN** the document starts with `# Welcome to Markion`
- **AND** contains an organized example for every required block and inline syntax category
- **AND** contains a raw HTML table sample and a raw HTML sample of other supported tags

#### Scenario: Welcome image resolves from bundled assets
- **WHEN** the welcome document is shown in Split Preview, Read mode, or Visual Edit and no file path is associated with the tab
- **THEN** the Markdown image whose destination is `assets/markion.png` loads the packaged branding PNG from the application resource root
- **AND** the preview does not present that image as a missing local file

#### Scenario: Starter content remains non-localized document text
- **WHEN** the application language is changed
- **THEN** the welcome Markdown sample remains fixed document content
- **AND** only user-interface chrome is localized

#### Scenario: Visual editing handles the example conservatively
- **WHEN** the welcome document is opened in Visual Edit mode
- **THEN** ordinary prose and list content remains source-backed and visually editable
- **AND** constructs requiring conservative source editing retain their source-editing affordance

### Requirement: Visual Edit block grips SHALL identify the current block format

When automatic grip-click popups are enabled, each visible Visual Edit block grip SHALL show a compact, theme-aware format symbol to the left of its drag dots and provide the localized format name on hover. The symbol SHALL reflect the block's current Markdown type, including heading levels H1–H6 and the distinction between bulleted, numbered and task lists. The symbol and dots SHALL share the existing grip gestures. The grip SHALL fit in the leading gutter and its visibility SHALL leave content width, row height and wrapping unchanged.

#### Scenario: Visible grips identify different types

- **WHEN** the user hovers eligible paragraphs, headings, list items, or other supported blocks in Visual Edit
- **THEN** each grip displays the corresponding format next to the dots
- **AND** hovering the grip shows the format name in the active language

#### Scenario: The current format follows block edits

- **WHEN** the user clicks the format symbol and converts the block using the quick-settings popup
- **THEN** the next time its grip is visible, the symbol identifies the new format
- **AND** Undo restores the previous format symbol

#### Scenario: The entire grip accepts block gestures

- **WHEN** the user Shift-clicks or drags the format side of the grip
- **THEN** the gesture extends or moves the block selection through the existing grip behavior
- **AND** the gesture leaves the automatic popup closed

### Requirement: List subtree operations SHALL preserve authored ownership
The editor SHALL use the complete parser-owned list item for structural moves and indentation, including paragraph content following nested items. Indentation SHALL change one level and preserve the subtree hierarchy or leave the source unchanged when the change cannot be proven safe.

#### Scenario: Reindent a complete subtree
- **WHEN** a list item is reindented and owns child items followed by a continuation paragraph
- **THEN** both the child items and paragraph keep their original owner

#### Scenario: Move a list item before independent prose
- **WHEN** sibling subtrees exchange places before an independent paragraph
- **THEN** the paragraph remains outside the list and a reverse move leaves it in place

### Requirement: Imported and escaped prose SHALL retain its literal meaning
Rich paste and document import SHALL preserve literal text that resembles Markdown syntax. Authored escaping SHALL protect Markion's inline extensions throughout preview and export. Real source styles and list structure SHALL remain available.

#### Scenario: Adjacent inline text forms a list lookalike
- **WHEN** pasted HTML supplies an ordered marker across adjacent inline nodes
- **THEN** the pasted text remains an ordinary paragraph with the complete marker visible

#### Scenario: Literal inline notation
- **WHEN** imported text contains literal entity, superscript, or strike notation
- **THEN** the preview and exported HTML display the original characters

### Requirement: Keyboard moves of one list subtree SHALL use adjacent sibling units

When the keyboard move command resolves a selection to a single complete list subtree, it SHALL use the same adjacent source-unit target as the block menu and keep the target's descendants together.

#### Scenario: A list parent moves down and back up with the keyboard
- **WHEN** the user moves a list parent below its sibling with the keyboard and moves it back up
- **THEN** both parents retain their respective descendants and the original order is restored
- **AND** following independent prose remains outside the list after each move

### Requirement: Adjacent HTML images wrap as an aligned group
In Read, Split Preview, and Visual Edit, adjacent images of the same alignment within the same flow of a standalone HTML block SHALL share a line when their display widths and spacing fit. Source whitespace and inline links SHALL preserve adjacency. When the pane narrows, whole images SHALL wrap in source order, and each line SHALL follow the resolved alignment. Each image SHALL retain its authored size hints, link, and pane-width limit.

#### Scenario: Centered README badges wrap with the pane
- **WHEN** a centered HTML paragraph contains linked Release, unlinked platform, and linked MIT image badges separated by source newlines
- **THEN** the three badges share a centered line at sufficient width
- **AND** they wrap in order into independently centered lines as the pane narrows

#### Scenario: Explicit HTML boundaries separate image lines
- **WHEN** consecutive images occur in different HTML paragraphs, or a `<br>` separates them
- **THEN** the authored boundary starts a new image line

### Requirement: Visual Edit task markers use consistent square dimensions

When task markers are rendered in Visual Edit, the checked and unchecked boxes SHALL use the same width and height at the configured rendered font size and align with the first line of their item. Only the checked state SHALL display a check mark.

#### Scenario: Mixed task states align in one list

- **WHEN** Visual Edit displays adjacent checked and unchecked tasks with their source prefixes hidden
- **THEN** both squares occupy the same dimensions and align with the first line of their respective items
- **AND** toggling either square keeps the marker and item text in place

### Requirement: Bounded floating formula editor
The floating Visual Edit formula editor SHALL wrap its draft within the field and allow vertical scrolling when the draft exceeds the available field height. The caret and pointer selection SHALL follow the wrapped lines while retaining the exact draft bytes.

#### Scenario: Edit a wide multiline formula draft
- **WHEN** a floating formula draft contains a long LaTeX line, hard line breaks, or multibyte text
- **THEN** the field wraps the line within its border, preserves hard line breaks, and provides access to the remaining lines by scrolling
- **AND** click and drag positions map to the corresponding draft offsets without changing the authored line breaks

### Requirement: Current-document text editing commands
In Source, Split Preview, and Visual Edit, editor text commands SHALL use the current source selection or an exact source range calculated for the active document. An earlier operating-system text query SHALL NOT prevent these commands from editing the current document. Platform callbacks with explicit ranges SHALL still be rejected when the reported document instance or version has changed.

#### Scenario: Backspace removes a blank line after another edit
- **WHEN** the operating system queries the document, an intervening edit changes the document, and the user presses Backspace at the start of an authored blank line
- **THEN** the command removes the preceding LF or complete CRLF, without changing any other source bytes
- **AND** one Undo restores the exact source and prior caret

#### Scenario: Delete at the end of the preceding line after another edit
- **WHEN** the operating system queries the document, an intervening edit changes the document, and the user presses Delete at the end of the line before an authored blank line
- **THEN** the command removes the following LF or complete CRLF and leaves the caret at the same source position
- **AND** one Undo restores the exact source and prior caret

#### Scenario: A stale IME callback follows a local command
- **WHEN** a platform callback supplies a range based on an earlier document version after an editor text command succeeds
- **THEN** the callback is rejected and leaves the current source, version, and undo history intact

#### Scenario: A local command follows an invalidated composition
- **WHEN** a document edit invalidates the range owned by an active IME composition and the user invokes an editor text command
- **THEN** the command uses the current source range or selection and clears the invalidated composition state

### Requirement: Empty Visual Edit documents display the writing prompt in distributed builds

Visual Edit SHALL display the localized writing prompt and provide an editable first line when the Markdown source is empty in a distributed build. The prompt SHALL be presentation-only.

#### Scenario: Open or create an empty document
- **WHEN** the user enters Visual Edit with a newly created draft or an empty Markdown file
- **THEN** the prompt is visible in the writing column and the user can begin typing on that line

#### Scenario: Deleting all text restores the prompt
- **WHEN** the user clears a document in Visual Edit
- **THEN** the prompt returns and the source is empty

### Requirement: Mixed clipboard representations preserve paste intent

When the clipboard also offers a bitmap preview, Paste as Plain Text SHALL prefer the Unicode string and ordinary paste SHALL preserve usable spreadsheet or rich text data. Image-only clipboard content SHALL retain the managed image import flow.

#### Scenario: Spreadsheet plus bitmap
- **WHEN** a document receives a rectangular TSV grid with an accompanying bitmap
- **THEN** ordinary paste inserts a Markdown table and plain paste inserts the original text, each undoable in one step

#### Scenario: Formatted text plus bitmap
- **WHEN** copied formatted text has an image preview
- **THEN** ordinary paste preserves the formatted text while focused text fields receive plain text

#### Scenario: Standalone image
- **WHEN** the clipboard contains only an image
- **THEN** paste continues to import the image as an asset

### Requirement: Strong emphasis can begin with punctuation next to text
With punctuation-adjacent bold enabled, an exact unescaped `**` between non-whitespace, non-punctuation text and punctuation SHALL be eligible to open strong emphasis if it did not close earlier formatting. It SHALL require a matching pair of asterisks in the same inline context. The closing pair MAY use the existing punctuation-adjacent closing rule. Read, Split Preview, Visual Edit, and document HTML SHALL agree on the bold content. The extension SHALL preserve original source ranges, escapes, code, and the usual behavior of other delimiters.

#### Scenario: Both ends touch punctuation
- **WHEN** the setting is enabled and the source contains `通过**“三层软硬绑定”**将` or `采用**“实拍”**`
- **THEN** the quoted phrase including both quotes is bold and the surrounding words are plain
- **AND** Visual Edit maps the two marker pairs to their original byte ranges

#### Scenario: A quoted phrase follows ordinary bold
- **WHEN** the setting is enabled and the source contains `的**精品独家漫剧**及**“真人+AI特效”混合剧**给予`
- **THEN** the two phrases are independently bold and `及` and `给予` stay plain

#### Scenario: Literal and incomplete delimiters
- **WHEN** the setting is enabled and a phrase is written as `通过\*\*“示例”\*\*将`, appears inside inline code, or ends with only one asterisk as in `采用**“示例”*`
- **THEN** those markers remain literal and introduce no emphasis

#### Scenario: Standard parsing remains available
- **WHEN** the user switches the setting off
- **THEN** text such as `采用**“实拍”**` follows standard CommonMark emphasis rules without changing document content or edit history

### Requirement: Multi-click selection remains stable until dragging starts
In Source and Visual Edit, a stationary pointer or minor jitter with the primary button held SHALL preserve the selected word or block. An intentional drag SHALL extend the selection normally, including when the pointer returns near the original press. Shift extension and single-click dragging SHALL remain available.

#### Scenario: Replace a word after incidental movement
- **WHEN** the user double-clicks inside "hello", the pointer moves slightly before release, and the user commits "HELLO" as a single replacement
- **THEN** only the whole word is replaced and one undo restores the original text

#### Scenario: Continue a deliberate drag
- **WHEN** the user drags past the click tolerance after a multi-click
- **THEN** selection follows the pointer until release

### Requirement: Saved documents follow relative Markdown links
Markion SHALL resolve a relative Markdown link from the containing document's directory, open or focus the target in the editor without discarding unsaved edits, and navigate to a requested heading when present. A missing destination SHALL report an open failure without passing the relative name to an external handler. Bundled drafts, same-document fragments and external URLs SHALL retain their navigation behavior.

#### Scenario: Open an index from a copied daily note
- **WHEN** the user follows the README.md link from a saved copy of the daily note
- **THEN** the editor displays the sibling index even when a different README.md is available elsewhere

#### Scenario: Follow a link to an open document
- **WHEN** a relative Markdown link refers to a heading in a document with unsaved changes
- **THEN** its existing tab is focused with its edits intact and the heading is reached

#### Scenario: Missing sibling document
- **WHEN** a relative Markdown link points to an absent file
- **THEN** the editor reports the failure and preserves the active document and its edits

### Requirement: Document definitions stay outside Visual Edit code payloads

Visual Edit SHALL open documents containing document-scoped footnote or link definitions followed by an unclosed fence without crashing. The code block SHALL expose only authored payload through the end of the block. Its editable ranges SHALL remain within the block at UTF-8 character boundaries.

#### Scenario: Empty footnote definition followed by an open fence

- **WHEN** a user opens a document containing an empty footnote definition, a three-backtick opening fence on the next line and a final x without a newline
- **THEN** the code editor contains exactly the single x and its payload ends at the document end

#### Scenario: Prose references and an unfinished multilingual code example

- **WHEN** a document contains resolved prose references and ends with an unclosed code fence containing Chinese text
- **THEN** the references remain navigable in prose
- **AND** the code payload preserves the original characters and line endings without any appended definitions

#### Scenario: An unfinished fence shares a footnote with a link

- **WHEN** a footnote contains a reference-style link followed by an unfinished nested fence
- **THEN** the link retains its document-scoped destination and the fence ends at the authored payload

### Requirement: Nested fences have one source owner in quoted lists and footnotes

Read, Split Preview and Visual Edit SHALL present a quoted list item or a footnote's direct prose before its nested fenced code, with each marker and code body shown once. Visual Edit SHALL give the code its own editable, disjoint source range for both closed and unfinished fences. A footnote's marker and direct prose preceding the fence SHALL stay together with document-scoped links intact. Subsequent prose SHALL remain available in authored order.

#### Scenario: A quoted bullet shares its line with an opening fence

- **WHEN** a quoted list starts with a fence on the bullet line followed by a quoted payload
- **THEN** the quoted list row precedes the code editor and the prefix has a single owner
- **AND** adding a closing fence does not duplicate the marker or move it below the code

#### Scenario: A footnote includes a reference link and a nested fence

- **WHEN** a footnote includes a reference-style link followed by an indented fenced example
- **THEN** the link retains its destination and the example occurs only in the code block
- **AND** closing the fence and continuing the footnote keeps the following text after the example

#### Scenario: Editing a nested payload

- **WHEN** the user edits a nested code payload and saves, then undoes once and saves again
- **THEN** only the payload changes on the first save and the second restores the original bytes including line endings

### Requirement: X11 composition anchor at first input
The X11 client SHALL supply XIM with the current editor caret in window-relative device coordinates before composition starts when geometry is available.

#### Scenario: Popup-only preedit after caret movement
- **WHEN** focus precedes layout or the user moves the caret before starting Chinese input in Visual Edit or Source
- **THEN** the client supplies the updated position before forwarding the initiating key without waiting for an inline preedit callback
- **AND** composition, cancellation and undo still use the active input handler

### Requirement: Frame-independent preview link clicks
Read mode SHALL process a primary-button link press and release in the same rendered frame exactly once, using the active document's link resolution.

#### Scenario: Quick first click on a missing relative target
- **WHEN** a user presses and releases a relative Markdown link before another paint and the target does not exist
- **THEN** the first click reports an open failure and leaves the source active

#### Scenario: Quick first click on an existing relative target
- **WHEN** the same gesture hits an existing sibling file
- **THEN** Markion opens or focuses the target in the application and preserves unsaved edits

#### Scenario: Selection across a link
- **WHEN** dragging makes a nonempty selection or the pointer is released outside the link
- **THEN** no link opens and the selection gesture terminates

### Requirement: Word clipboard emphasis respects standard font weight
Rich paste SHALL preserve bold tags when only the bidirectional weight is normal. Explicit CSS font-weight SHALL take priority.

#### Scenario: Word copies a bold Latin run
- **WHEN** a user pastes Word HTML containing a bold tag with mso-bidi-font-weight normal
- **THEN** the inserted Markdown retains strong emphasis and a single undo restores the previous text

### Requirement: Pointer edits preserve CRLF boundaries
Source and Visual Edit SHALL place end-of-line pointer hits before both bytes of a CRLF.

#### Scenario: Click beyond visible text
- **WHEN** the user clicks after A in a line ending with CRLF and types x
- **THEN** the saved line contains Ax followed by the intact CRLF

### Requirement: X11 XIM InputContext and focus lifecycle
The X11 client SHALL manage a valid XIM InputContext bound to a real X11 window without leaking contexts across focus transitions, and SHALL synchronize XIM focus state with X11 window focus changes.

#### Scenario: Repeated focus cycles reuse the window's InputContext
- **WHEN** a focused X11 window loses focus and regains focus repeatedly (for example via window activation, pointer click, or Alt+Tab)
- **THEN** the X11 client sends `ResetIc` followed by `UnsetIcFocus` on `FocusOut` without destroying the InputContext
- **AND** on `FocusIn` it reuses the existing InputContext, updates `SpotLocation` when caret geometry is available, and sends `SetIcFocus` without creating duplicate InputContexts

#### Scenario: Deferred InputContext creation avoids unnamed contexts
- **WHEN** the XIM handshake completes before any window has focus, or a window receives `FocusIn` before the XIM handshake completes
- **THEN** the X11 client does not create an InputContext for window `0` or with an uninitialized input method ID
- **AND** once both the XIM handshake is ready and a window holds focus, it creates one InputContext for that window and sends `SetIcFocus` upon receiving the creation reply

#### Scenario: Window disposal and same-process window switch clean up prior contexts
- **WHEN** focus moves to another X11 window in the same process or the window owning the InputContext is closed
- **THEN** the X11 client releases focus if held and sends `DestroyIc` for the previous window's InputContext so no orphaned InputContexts remain in the IM server

### Requirement: Untitled history restores modification state
Undo and redo for untitled drafts SHALL restore the modification state of the corresponding history entry. Named documents SHALL continue comparing content to their live disk identity.

#### Scenario: Undo the first edit of a blank draft
- **WHEN** the writer types into a new blank document and undoes the change
- **THEN** the blank draft is clean and can close without a save prompt, and redoing the edit makes the draft dirty again

#### Scenario: Return to unsaved work
- **WHEN** undo returns to a dirty untitled draft, including a recovered draft
- **THEN** unsaved work remains protected

### Requirement: Cancelling unchanged marked input
The editor SHALL finish composition feedback when the marked range becomes empty. When cancellation restores the exact pre-composition source, the editor SHALL reconcile unsaved state and retain the user's earlier undo and redo history.

#### Scenario: Cancel in a saved document
- **WHEN** the user starts Pinyin at a caret and cancels without committing
- **THEN** the original saved text remains clean and the status stops reporting composition

#### Scenario: Cancel after a genuine edit
- **WHEN** the user cancels a composition that followed an unsaved edit
- **THEN** the prior edit stays unsaved and one Undo reaches that edit

### Requirement: Source-only editing isolation
Data and Code tabs SHALL use source editing semantics for input, caret movement, completion and editing commands under every stored Markdown view preference. These operations SHALL leave Markdown derivation caches cold on an initially cold source document.

#### Scenario: Literal source punctuation and navigation
- **WHEN** a user types a colon, slash or ideographic comma, moves the caret or presses Enter in a source-only tab
- **THEN** the tab keeps source selection and literal input without Markdown menus, list continuation or Visual block queries

#### Scenario: Markdown controls across tab changes
- **WHEN** the user switches from Markdown to source-only content and invokes a Markdown formatting or link action
- **THEN** the source remains unchanged and no document overlay opens
- **AND** returning to Markdown restores the previous view and normal completion behavior

### Requirement: Raw-text elements in HTML previews
Shared HTML block previews SHALL omit script and style bodies from text, styling, image references and preview-based exports. Authored source SHALL remain editable. In Visual Edit, an HTML block whose only content is a skipped raw-text body SHALL present an editable row and source toggle without exposing that body until the source is revealed.

#### Scenario: Matching closing tag
- **WHEN** a complete script or style opener with optional attributes precedes markup-like body text and a matching case-insensitive closing tag
- **THEN** only surrounding visible content contributes to preview and derived output

#### Scenario: Invalid or absent closing tag
- **WHEN** the body contains a longer closing name or no valid matching closing tag
- **THEN** suppression continues until the first valid matching close or the end of the HTML fragment

#### Scenario: Hidden-only block remains editable
- **WHEN** a Visual Edit HTML block contains only a script or style body
- **THEN** its collapsed presentation does not expose the body
- **AND** the user can reveal and edit the authored source

### Requirement: Bounded malformed HTML tag lookahead
In shared preview and table scanning, work spent looking ahead for tag endings SHALL be bounded linearly in the fragment length for repeated truncated candidates.

#### Scenario: Repeated incomplete candidates
- **WHEN** an HTML fragment or cell contains a long run of incomplete tags or an unterminated quoted attribute
- **THEN** the scanner preserves literal fallback, recovers subsequent complete tags and avoids repeated scans of the same suffix

#### Scenario: Repeated raw-text openers
- **WHEN** script or style opening tags repeat without a closing tag
- **THEN** the scanner consumes the hidden suffix once per pass

### Requirement: Visual drags respect hidden inline boundaries

In Visual Edit a drag within hidden inline formatting SHALL select only the corresponding content bytes in either direction. Copy, cut and replacement SHALL use that range. Drags spanning complete formatted text and adjacent prose SHALL include paired syntax. Single-click caret placement, atomic token snapping and explicit source selection SHALL remain unchanged.

#### Scenario: Drag over strong text before punctuation
- **WHEN** a user drags over just `bold 中文` in `格式 **bold 中文**、后文` in either direction
- **THEN** copying yields `bold 中文` and replacing the selection with `8` produces `格式 **8**、后文`
- **AND** one undo restores the original bytes

#### Scenario: Selection ends inside a styled passage
- **WHEN** a user drags over a suffix of emphasis, strikethrough, inline code or a link label up to its last displayed character
- **THEN** the selected range excludes the invisible closing syntax and any link destination

#### Scenario: Drag extends across a complete formatted span
- **WHEN** a user selects the visible text from the start of `a **bold** tail` through the last character of `bold`
- **THEN** the selection covers `a **bold**` and leaves the following space and text untouched

#### Scenario: Table cell editing keeps its boundaries
- **WHEN** a user drags over formatted text within one rendered table cell
- **THEN** replacement preserves the surrounding inline syntax, neighboring cells and table delimiters
