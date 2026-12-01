## ADDED Requirements

### Requirement: Bounded floating formula editor
The floating Visual Edit formula editor SHALL wrap its draft within the field and allow vertical scrolling when the draft exceeds the available field height. The caret and pointer selection SHALL follow the wrapped lines while retaining the exact draft bytes.

#### Scenario: Edit a wide multiline formula draft
- **WHEN** a floating formula draft contains a long LaTeX line, hard line breaks, or multibyte text
- **THEN** the field wraps the line within its border, preserves hard line breaks, and provides access to the remaining lines by scrolling
- **AND** click and drag positions map to the corresponding draft offsets without changing the authored line breaks

## MODIFIED Requirements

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
