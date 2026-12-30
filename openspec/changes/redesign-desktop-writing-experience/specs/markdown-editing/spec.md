## MODIFIED Requirements

### Requirement: Context-labeled hover flyouts
Visual Edit editing menus SHALL offer separate Row and Column hover flyouts for tables, insertion for ordinary blocks and image scaling as applicable. The ordinary editing context menu SHALL start with applicable selection or caret actions. It SHALL expose formatting of the clicked block and its whole-unit actions through a single child menu named for that object. Insert SHALL be the final ordinary-block root item and SHALL offer new paragraphs, H1–H5, bulleted/numbered/task lists, quotes, code blocks, dividers, tables, all five supported GFM callout kinds, display formulas, and Link/Image settings. Block insertion on non-empty targets SHALL add a new source unit after the clicked complete block without converting it or replacing unrelated selected text, preserve neighbors and line endings, place the caret inside the new payload, and create one undo entry. Inline settings SHALL retain exact selection/caret targeting. Flyouts SHALL open without clicking, remain pointer-accessible beside the root, fit the viewport by flipping/scrolling, and support keyboard Right/Enter/Left/Escape. Clipboard and inline editing SHALL preserve the captured selection scope. Whole-unit commands SHALL identify their actual context in localized labels. Changing hover or selection presentation SHALL not mutate canonical source, history or per-version derivations. Stale target/page callbacks SHALL not select or execute a different action.

The Insert flyout SHALL use the same compact button dimensions, spacing, theme styling, localized tooltips, and hover/keyboard-selected states as the root menu. Paragraph and H1–H5 SHALL occupy one six-button row, with distinct H1–H5 captions. Bulleted/numbered/task lists, quote, code block, and divider SHALL occupy the following six-button row. The five supported callout kinds SHALL appear as a separate compact icon row with localized tooltips identifying each kind. Table and Link/Formula/Image SHALL remain labeled insertion actions separated from compact groups. All existing insertion actions SHALL retain their order, availability, captured targets, and pointer/keyboard dispatch behavior. Keyboard scrolling SHALL keep the selected compact button or labeled action visible without scrolling the document.

#### Scenario: Block controls precede editing controls
- **WHEN** the user opens the dedicated block grip menu on a convertible paragraph
- **THEN** direct block conversion and whole-unit operations take priority over any applicable inline editing
- **AND** the ordinary text context menu retains the distinct selection-first ordering below

#### Scenario: Editing controls precede whole-block controls
- **WHEN** an ordinary paragraph, heading or supported block context menu opens
- **THEN** applicable clipboard and inline actions come first, a named child menu offers the clicked block's structural actions, and Insert comes last
- **AND** current/disabled states and keyboard reachability are retained

#### Scenario: Context menus omit H6
- **WHEN** the user opens the right-click block submenu or the Insert flyout
- **THEN** heading choices are limited to H1–H5 and no H6 command is shown
- **AND** existing H6 document content and other heading-formatting entry points retain their support

#### Scenario: Insert into an empty paragraph
- **WHEN** a context menu opens on an exactly mapped empty document, blank paragraph or document-end insertion row
- **THEN** the empty paragraph is identified in the active language and the Insert flyout's supported block, callout and inline settings actions are enabled independently of whole-block clipboard/deletion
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

#### Scenario: Insert uses the root menu's compact presentation
- **WHEN** an ordinary block's Insert flyout opens in a viewport with sufficient space
- **THEN** paragraph and H1–H5 appear in one compact row and list/quote/code/divider controls appear in the next compact row
- **AND** five callout buttons form a separate compact group, while Table and Link/Formula/Image retain labeled entries
- **AND** button sizing, spacing, tooltips and theme states match the root menu, with no H6 action or missing insertion command

#### Scenario: Compact insertion actions preserve exact dispatch
- **WHEN** a compact heading, list or callout insertion button is confirmed by pointer or keyboard
- **THEN** the corresponding existing insertion command targets the captured block and remains one undoable canonical edit
- **AND** a heading insertion button labeled H2 inserts Heading 2 rather than converting the clicked block or selecting a neighboring button's command

#### Scenario: Compact insertion remains reachable in a small viewport
- **WHEN** the Insert flyout opens near a viewport edge and the user navigates through every insertion action
- **THEN** the flyout stays within the usable viewport and menu-local scrolling keeps the selected button or labeled action visible
- **AND** opening, navigating, scrolling and dismissing preserve source, selection, version, history, dirty state and shared per-version derived caches

### Requirement: Block grips SHALL provide optional compact quick settings

When automatic grip-click popups are enabled, completing an ordinary non-drag click on an eligible Visual Edit block grip SHALL select that single complete source unit and open a nearby compact quick-settings popup. Ordinary grip clicks SHALL tolerate sub-threshold pointer jitter without entering drag, SHALL NOT be lost to intermediate-frame layout shifts caused by moving focus or selection between press and release, SHALL NOT be suppressed by a non-semantic macOS `function` modifier flag (`NSFunctionKeyMask`), and SHALL NOT be dismissed by zero-delta or sub-threshold trackpad/mouse scroll-wheel phase noise. Selecting a block via its grip SHALL NOT expand a following collapsible source block solely because the exclusive selection end equals that next block's start. When a platform input method synchronously commits an active composition immediately before a grip press, the grip gesture SHALL resolve the unambiguously corresponding block in the committed document version while genuinely stale targets continue to be rejected. Display math blocks with a Visual Edit math editor SHALL expose the same block-leading grip chrome as other reorderable blocks. For ordinary prose the popup SHALL offer direct Text, H1–H6, bulleted/numbered/task list, quote and code changes, divider and table insertion, Duplicate, Move Up, Move Down, separated Delete, Copy, Cut, eligible Paste and Add Below. Specialized grips SHALL prioritize commands applicable to the actual object, retain supported structural conversions in a named group and omit unrelated insertion settings. It SHALL identify the current type, use localized labels or tooltips and active-theme colors, and distinguish temporarily disabled operations from enabled ones. Every enabled command SHALL be reachable by pointer and keyboard. Shift-click SHALL extend a block range without opening the popup. Dragging past the grip drag threshold SHALL retain complete selected-unit reordering and SHALL NOT open a click popup. Disabled automatic popups SHALL retain selection-only clicks. Opening/dismissing the popup after selection SHALL leave source, version, history, dirty state, the established selection and derived caches unchanged.

#### Scenario: Completed click opens nearby quick settings
- **WHEN** automatic popups are enabled and the user clicks and releases an eligible block grip without dragging or extending selection
- **THEN** only that complete block unit is selected and a compact popup opens near the grip within the viewport
- **AND** its enabled type controls and editing actions are reachable without being obscured by later document content

#### Scenario: Small pointer jitter during a grip click still opens quick settings
- **WHEN** automatic popups are enabled and the pointer drifts slightly within the grip click-slop radius (for example 3–4 px on a macOS trackpad or Magic Mouse) between mouse-down and mouse-up
- **THEN** no block drag starts
- **AND** releasing the button selects that block and opens its compact quick-settings popup

#### Scenario: Mid-click intermediate-frame layout shift does not drop the grip popup
- **WHEN** the caret is inside an earlier block whose height collapses on defocus (such as an expanded math/diagram/HTML source pane or a wrapped block with revealed Markdown markers) and one or more frames render between grip mouse-down and mouse-up
- **THEN** the ordinary grip press does not collapse the earlier block before release
- **AND** releasing the click selects the clicked block and opens its quick-settings popup

#### Scenario: Zero-delta and micro scroll events do not prematurely dismiss the popup
- **WHEN** a Visual Edit block menu is open and the surface receives zero-delta scroll-phase events (such as trackpad `Started` or `Ended`) or sub-threshold micro scroll deltas
- **THEN** the block menu remains open
- **AND** a deliberate scroll exceeding the dismissal threshold closes the menu without mutating source, selection, version, history or derived caches

#### Scenario: Synchronous IME commit before grip press resolves the current block
- **WHEN** an active IME composition commits immediately before a grip mouse-down, advancing the document version from `V` to `V + 1` before the next frame renders
- **THEN** the grip gesture unambiguously relocates the pressed block across that IME change set and opens its quick-settings popup on release
- **AND** genuinely stale targets from unrelated or external changes remain rejected without mutating source or selection

#### Scenario: Display math block exposes the block-leading grip
- **WHEN** a document in Visual Edit contains a display math block (`$$...$$`)
- **THEN** the math block renders its block-leading grip with the math format symbol in the leading gutter
- **AND** clicking the grip selects the math block and opens its quick-settings popup

#### Scenario: macOS function flag does not suppress the grip popup and exclusive ends keep following collapsible blocks closed
- **WHEN** a grip click carries macOS `NSFunctionKeyMask` (`modifiers.function == true`) with no Shift/Ctrl/Alt/Cmd modifier on a block immediately before a collapsible HTML, math, diagram, or front-matter block
- **THEN** the click opens the block quick-settings popup for the clicked block
- **AND** the following collapsible block remains collapsed instead of expanding its source pane

#### Scenario: Shift and drag remain selection gestures
- **WHEN** the user Shift-clicks another block grip or drags an already selected block range past the grip drag threshold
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

#### Scenario: A prose grip has a direct H6 action
- **WHEN** the user opens the grip for a convertible prose paragraph
- **THEN** the six heading levels are directly reachable alongside Text and choosing H6 performs one undoable conversion
- **AND** heading depth in the Paragraph menu and the H1 through H5 insertion and slash catalogs remain independent

#### Scenario: Type-specific block commands
- **WHEN** the user opens the grip of a rendered fence, diagram, display formula or image
- **THEN** a localized type name and the supported source, formatting or object actions precede generic operations
- **AND** unrelated Link, Formula and Image settings do not appear as a bank of inactive commands
- **AND** opening the menu alone does not expand hidden source

### Requirement: Visual Edit SHALL support exact block transformations and operations
A supported Visual Edit prose block SHALL expose compact commands to turn it into Text, Heading 1 through Heading 5, Bulleted List, Numbered List, Task List, Quote or Code Block, and to Copy, Cut, Duplicate, Move Up, Move Down, Add Below or Delete it. Its grip SHALL offer direct heading and list conversion including Heading 6. The ordinary editing menu SHALL use H1–H5 for conversions. Suitable prose targets SHALL also offer Paste and inline Link, Formula and Image settings through existing clipboard, editor and resource behavior. The ordinary Insert flyout SHALL provide display formula insertion. Image targets SHALL retain width and alignment presets, Image Properties, replacement, save and upload actions. Both menus SHALL identify the current type and temporary unavailability, use localized labels or tooltips and separate explicitly named destructive actions.

The ordinary right-click and keyboard menu SHALL open without collapsing or expanding an exact text or content selection. Clipboard and inline commands SHALL come first and target the captured selection or, in its absence, the exact pointer or caret location. A named child menu SHALL expose supported structural conversions, whole-unit clipboard actions, duplication, movement, insertion below and deletion for the captured block. Insert SHALL come last at the root. Table cells SHALL retain separate Row and Column flyouts and labeled whole-table operations at the root. A grip SHALL retain whole-block selection, clipboard behavior, dragging and the automatic-menu preference. An ordinary prose grip SHALL expose compact direct formatting controls without a format submenu. For supported blocks the whole-unit group SHALL place Insert Divider Below and Insert Table Below immediately after Insert Paragraph Below. Labels SHALL identify both the unit and the direction. Divider and Table SHALL be insertions only. No transform SHALL replace authored content with a divider or empty table template.

Each enabled action SHALL be operable with pointer and keyboard. Both menus SHALL render above all Visual Edit rows and media near their invoking pointer, grip or caret inside the usable viewport. Menu-local scrolling and keyboard navigation SHALL keep overflow commands reachable. Showing, positioning, navigating, scrolling within or dismissing menus SHALL NOT change source, version, established selection, history, dirty state or derived-cache identity. Every operation SHALL validate the current document identity, version and exact ownership. Source changes SHALL use the canonical mutation and undo path and preserve unrelated bytes, line endings, persistence and recovery behavior, tab isolation and cache invariants.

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
- **WHEN** the user opens the grip on an eligible prose block or enters the named block submenu of its ordinary editing menu
- **THEN** both present Text, H1–H5 and list/quote/code conversions in a compact grid, and the grip also offers H6
- **AND** divider/table insertion below, insertion settings, clipboard/block actions and separated Delete remain reachable according to target availability

#### Scenario: Insertion settings preserve the clicked block and source until confirmation
- **WHEN** the user activates inline Link, Formula or Image settings from a valid prose grip where offered
- **THEN** settings target the exact selected text in that block, otherwise its editable caret position, otherwise its editable content end
- **AND** opening/canceling preserves source, selection, version, history, dirty state and derived-cache identity
- **AND** confirmation replaces only the captured range through existing source-backed editors/resources and one Undo restores the source

#### Scenario: Paste affects the clicked block
- **WHEN** the user invokes Paste from the grip of a valid prose block while the previous caret or selection belonged to another block
- **THEN** the existing clipboard command inserts at the resolved editable target in the clicked block
- **AND** unrelated text and line endings remain intact and one Undo restores the prior source

#### Scenario: Image menu retains practical controls
- **WHEN** an exactly mapped image block menu opens, or an image is right-clicked without an active text/content selection
- **THEN** width and alignment presets are compact direct controls and Image Properties, replacement, save, upload and block operations remain reachable
- **AND** unavailable or stale image operations do not guess a mutation

#### Scenario: Insert a divider below a complete table
- **WHEN** the user selects Insert Divider Below from a table block-grip menu
- **THEN** the full table, including authored cells, alignments and any column-width comment, remains byte-identical and a new standalone divider is inserted after it
- **AND** a blank paragraph below the divider receives the caret, without consuming the following block or an unrelated selection
- **AND** source separators preserve LF/CRLF, including a table at document end, and one Undo restores the original source and selection while Redo restores the insertion

#### Scenario: Insert templates without discarding prose or code
- **WHEN** the user activates Insert Divider Below or Insert Table Below on a non-empty paragraph, heading, code block or table block
- **THEN** the new block is inserted after the complete captured source unit and all original bytes are retained
- **AND** the divider continuation paragraph or new table receives the caret, and the insertion is one atomic history entry
- **AND** a direct attempt to replace non-empty block content with either template is rejected without mutation

#### Scenario: Empty paragraph insertion and stale commands stay safe
- **WHEN** divider insertion is chosen from Insert on an exactly mapped empty paragraph, or an insertion command carries a stale document/block capture
- **THEN** the live empty paragraph is reused with valid block separation and a blank continuation paragraph below the new divider, while a stale capture produces no mutation
- **AND** opening, navigating and dismissing menus preserve canonical selection, source, version, dirty state, history and shared per-version derivations until confirmation

#### Scenario: Compact insertion below remains accessible
- **WHEN** a block grip or the named block submenu opens in either theme or a constrained viewport
- **THEN** the compact divider/table insertion controls are grouped with Insert Paragraph Below, have scoped localized tooltips, and remain reachable by pointer and keyboard through menu-local scrolling
- **AND** ordinary Insert flyout and slash insertion remain available with their existing catalogs

## ADDED Requirements

### Requirement: Selection and object actions have distinct visible scope
Visual Edit SHALL distinguish the exact active selection from the clicked or keyboard-targeted object in both visual cues and localized action names. Each action on a given scope SHALL appear at most once per menu level. Destructive items SHALL name their scope, be separated from routine actions and never receive initial keyboard focus. A block-grip popup SHALL keep complete-unit actions separate from selection editing. The existing automatic toolbar preference and keyboard context menu SHALL remain effective.

#### Scenario: Select in A and invoke on B
- **WHEN** prose in A is selected and the user opens the context menu on paragraph B
- **THEN** the selection remains visible and the separately identified object submenu refers to B
- **AND** Copy takes only the selection and a block conversion from the submenu changes only B

#### Scenario: No captured selection
- **WHEN** a context menu is invoked at a caret or an exact pointer hit without a selection
- **THEN** selection-only deletion, Cut and Copy cannot run and the menu prioritizes Paste and Select All
- **AND** Paste uses the captured position while closing without action preserves the original caret

#### Scenario: Captured unit and clipboard safety
- **WHEN** the active tab, source version, required selection, view or captured object changes before confirmation
- **THEN** the previous menu cannot write to the document or clipboard or dispatch a command at the new position

#### Scenario: Image object with no independent text selection
- **WHEN** an image object has been selected and its context menu opens
- **THEN** the user can distinguish image properties, sizing, alignment, replacement, local saving and supported upload from editing text
- **AND** duplicate commands on the same object are suppressed, without weakening resource policies or enabling automatic uploads

### Requirement: Read and return to editing
A direct reading round trip SHALL remember the originating editable mode, text selection and viewport for the active document. Entering Read through the direct control SHALL align to the first visible content of the initiating pane where a trustworthy mapping exists, falling back to a valid reading location otherwise. Returning SHALL restore the originating editing point after ordinary reading scrolls. Newer explicit navigation or edits SHALL take precedence. Existing mode commands, structured selection exit, search domains, document fidelity, history and content-kind limits SHALL remain effective.

#### Scenario: Scroll away and resume a draft
- **WHEN** the writer enters Read from a split Markdown view, scrolls several sections and chooses Return to Editing
- **THEN** the original split layout, text selection and editing location return on the unchanged document
- **AND** reading does not enable replacement, change source bytes, create an undo step or discard either pane's location

#### Scenario: A newer navigation takes priority
- **WHEN** the reader deliberately jumps to another heading and then returns
- **THEN** the writer resumes at the explicitly chosen location and the old return record cannot override that jump

#### Scenario: Changed document or missing origin
- **WHEN** a return record is absent or no longer valid after a tab change, reload or edit
- **THEN** the current document resumes a supported editing state without applying a stale selection, viewport or mode from another document

#### Scenario: Edit from the reading location
- **WHEN** a reader explicitly chooses Edit Here at a uniquely mapped prose position via pointer or keyboard in Read
- **THEN** the application enters a supported editor and reveals the mapped location without changing text
- **AND** the command is unavailable at ambiguous positions, for unsupported documents and in the read-only pane of Split Preview

### Requirement: Stable viewport and uninterrupted input
Changing reading measure, resizing a pane or completing deferred media layout SHALL keep a reliably mapped visible text anchor within one rendered line of its previous vertical position when scroll bounds permit. Later user navigation, ongoing composition and intentional typewriter positioning SHALL take precedence over delayed adjustments. Menu visibility alone SHALL NOT reflow the document.

#### Scenario: A late image grows above the visible text
- **WHEN** a reader is in the middle of a document and an image above the current paragraph finishes loading
- **THEN** the same visible text stays within one rendered line of its prior viewport position
- **AND** an adjustment scheduled before a newer user scroll cannot pull the reader back

#### Scenario: Composition and dismissal priority
- **WHEN** a user has marked text and tries to switch mode or dismiss a transient surface
- **THEN** composition receives priority and no marked text is lost, committed twice or misinterpreted as a document command
- **AND** after composition ends Escape dismisses the innermost interaction before immersion or block selection

#### Scenario: Empty slash results
- **WHEN** an eligible slash query has no matching command
- **THEN** arrows and Enter retain their ordinary editor behavior and no unrelated item is inserted
- **AND** composition, literal paths, excluded structured fields and disabled completion retain their existing guards
