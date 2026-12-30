## MODIFIED Requirements

### Requirement: Source-backed Visual Edit mode
The editor SHALL provide a Visual Edit mode whose default presentation contract is WYSIWYG (what you see is what you get): every Markdown construct SHALL be presented as close to its rendered result as the editor can edit through an exact, lossless source mutation. `MarkdownDocument.text` SHALL remain the single canonical editable representation — Visual Edit is a presentation and editing contract over that text, not a parallel rendered document model. Every Visual Edit mutation SHALL flow through the existing source-mutation path (dirty-state, undo/redo, autosave, recovery, per-tab isolation), and SHALL NOT edit an inferred rendered tree. Constructs that the editor currently cannot present in rendered form are classified as **WYSIWYG coverage gaps** under the `WYSIWYG coverage roadmap` requirement, not as accepted end states; each gap SHALL show raw source only as a transitional measure until a future change closes it. While Show syntax markers while editing is on, math SHALL be rendered while unfocused and SHALL reveal its complete authored delimiter group when focused. While Show syntax markers while editing is off, inline math SHALL stay rendered in the line and its payload SHALL be edited only through the off-flow editor in `Stable visual inline editing`; display and fenced math SHALL keep the payload editor beside the rendered formula. Math SHALL NOT be mutated through an inferred rendered formula tree.

#### Scenario: Visual prose editing updates Markdown source
- **WHEN** the user edits visible prose inside a paragraph, heading, blockquote, or list item in Visual Edit mode
- **THEN** the corresponding Markdown source text is updated
- **AND** the document dirty flag and undo history are updated through the existing document mutation path

#### Scenario: Visual formatting actions remain source-backed
- **WHEN** the user applies bold, italic, inline code, link, image, heading, list, task list, blockquote, or fenced-code formatting in Visual Edit mode
- **THEN** the editor updates the underlying Markdown markers in `MarkdownDocument.text`
- **AND** switching to Source mode shows Markdown source that represents the visual result

#### Scenario: Focused syntax can be exposed for editing
- **WHEN** Show syntax markers while editing is on and the cursor enters visually formatted inline content whose hidden Markdown syntax is needed for precise editing
- **THEN** the editor SHALL reveal the smallest complete source syntax group for that focused content (progressive-reveal WYSIWYG)
- **AND** the construct SHALL NOT be mutated through an ambiguous rendered-tree edit

#### Scenario: Unfocused math is rendered in Visual Edit
- **WHEN** valid inline, display, or fenced math is visible in Visual Edit and neither its source range nor delimiter group is focused
- **THEN** inline math appears as a baseline-aligned formula atom and display math appears as a typeset block
- **AND** the authored Markdown remains the canonical content

#### Scenario: Focused inline math reveals one complete source group
- **WHEN** Show syntax markers while editing is on and the caret or a selection endpoint enters an inline math source range in Visual Edit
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

### Requirement: Progressive Markdown marker reveal in Visual Edit
Visual Edit SHALL keep supported paragraph, heading, list-item, and blockquote content visually rendered while it is focused. When precise editing requires Markdown syntax and Show syntax markers while editing is on, the editor SHALL reveal only the smallest complete inline syntax group whose source mapping is proven exact, while `MarkdownDocument.text` remains the canonical representation. While Show syntax markers while editing is off, inline reveal groups SHALL stay out of the text flow as specified by `Stable visual inline editing`. Structural prefixes of headings, lists, tasks and quotes SHALL remain rendered by default, including at their boundaries and on empty rows. With Show syntax markers while editing enabled, the existing local prefix reveal SHALL apply. Display-to-source and source-to-display mappings SHALL remain UTF-8-safe and monotonic for pointer placement, selection, keyboard navigation, platform text input, and IME caret geometry. Syntax whose mapping is nested, overlapping, byte-inexact, or otherwise ambiguous MUST use a conservative source-backed edit island. Caret-triggered syntax reveal scenarios elsewhere in this capability apply only while Show syntax markers while editing is on; `Stable visual inline editing` governs the default path.

#### Scenario: Focusing plain prose preserves visual rendering
- **WHEN** the user places the caret in plain text inside a supported visual paragraph, heading, list item, or blockquote
- **THEN** the block remains in its rendered visual style
- **AND** the entire block is not replaced by raw Markdown source

#### Scenario: Active inline syntax is revealed locally
- **WHEN** Show syntax markers while editing is on and the caret enters exactly mapped strong, emphasis, strikethrough, or inline-code content in a supported visual block
- **THEN** the complete markers for that active inline construct are revealed together with its content
- **AND** other supported content in the same block remains visually rendered

#### Scenario: Active link exposes its destination
- **WHEN** Show syntax markers while editing is on and the caret enters an exactly mapped inline link label or its hidden source syntax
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
- **WHEN** Show syntax markers while editing is on and source-based keyboard navigation moves the caret into a currently hidden marker range
- **THEN** the next Visual Edit render reveals the owning syntax group
- **AND** subsequent caret geometry and input use an identity-mapped visible source position

#### Scenario: Caret at heading prefix end reveals the marker
- **WHEN** Show syntax markers while editing is on and the Visual Edit caret is at the end of an ATX heading prefix (the first title position, including on an empty heading)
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

### Requirement: Revealed list structural prefixes align with the unfocused marker edge
While a list row's structural prefix is revealed for editing (caret on the marker, its following spaces, or an empty item), Visual Edit SHALL start the row's revealed source text at the same left edge the marker glyph occupies while the row is unfocused, instead of reserving the marker column width and shifting the revealed text to the right. The unfocused marker presentation (bullet, number, or task checkbox in the marker column) SHALL remain unchanged, and hiding the marker column SHALL NOT affect task-checkbox hit targets, which exist only while the prefix is hidden.

#### Scenario: Caret on a top-level bullet marker
- **WHEN** Show syntax markers while editing is on and the caret sits on the `-` marker or the space following it in a top-level list row
- **THEN** the revealed `-` is painted at essentially the same left edge where the bullet glyph renders while the row is unfocused, without the reserved marker-column offset

#### Scenario: Empty and nested items keep working text flow
- **WHEN** an empty list item (`- ` with no content) or a nested item has its prefix revealed
- **THEN** the revealed source text still flows from the row's left edge, and pointer placement, text input, and IME caret geometry follow the same painted positions

### Requirement: Unfocused Visual Edit block markers stay hidden after Enter
When the Visual Edit caret leaves a heading, ordered or unordered list item, task-list item, or blockquote row — including by pressing Enter to start the next paragraph or list item — that row SHALL hide its structural Markdown prefixes (`#`–`######`, list/task markers, `>`) and present the rendered form (heading typography, list/task glyph, quote bar). Hiding prefixes SHALL NOT rewrite `MarkdownDocument.text`. A line whose source is a just-typed ATX, list, task, or quote prefix (with optional heading title text) SHALL be classified as that block on the next derivation so the unfocused row does not keep the marker characters as visible prose. With Show syntax markers while editing enabled, focusing the row SHALL still reveal the prefix through the existing progressive-reveal mapping.

#### Scenario: Enter after a heading hides the hashes
- **WHEN** the Visual Edit caret is in an ATX heading and the user presses Enter, producing a following paragraph
- **THEN** the heading row paints without visible `#` markers
- **AND** the heading source still contains those hashes
- **AND** moving the caret back to the heading start reveals the prefix only with marker display enabled

#### Scenario: Enter after a list item hides the previous marker source
- **WHEN** the caret is in a non-empty list or task item and the user presses Enter to continue the list
- **THEN** the previous item shows the rendered bullet, number, or checkbox glyph rather than `- ` / `1. ` / `- [ ]`
- **AND** only with marker display enabled, the new item may reveal its prefix while it owns the caret

#### Scenario: Typed heading prefix becomes a heading, not leftover prose
- **WHEN** the user types `## Title` at the start of a Visual Edit paragraph and presses Enter
- **THEN** the previous row is a heading whose unfocused presentation hides `##`
- **AND** the following row is a paragraph

#### Scenario: Caret leave without Enter also hides prefixes
- **WHEN** the user clicks another Visual Edit row so a heading or list row no longer owns the caret
- **THEN** that row hides its structural prefixes
- **AND** document version, dirty state, and derived Markdown caches are unchanged

### Requirement: Visual Edit blockquote and GFM alert fidelity
Visual Edit SHALL render blockquote content without discarding authored structure. A blockquote that opens with a GFM alert marker line (`> [!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, or `[!CAUTION]`) SHALL present that line as a styled callout title row within the same visual quote group as the alert body, not as a raw-source island or other unstyled block. Quoted paragraphs written across consecutive lines (lazy continuation) SHALL preserve the authored line breaks in the rendered row. Every blockquote byte SHALL keep exactly one visual owner, and with Show syntax markers while editing enabled, focusing a callout title row SHALL reveal its exact authored source line through the same progressive marker-reveal behavior as other hidden blockquote markers.

#### Scenario: GFM alert renders as a callout title plus body
- **WHEN** the document contains a GFM alert such as `> [!NOTE]` followed by one or more quoted body lines and Visual Edit is active
- **THEN** the marker line renders as a callout title row labeled for the alert kind inside the quote group's visual styling
- **AND** the body lines render as quoted content directly below the title row
- **AND** no raw-source island or unsupported block appears for the marker line

#### Scenario: Focusing the callout title reveals its source
- **WHEN** Show syntax markers while editing is on and the caret enters the callout title row in Visual Edit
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

### Requirement: Stable visual inline editing
Visual Edit SHALL offer Show syntax markers while editing, defaulting to off. While it is on, caret and selection entry SHALL continue to splice the smallest proven inline syntax group into the line. While it is off, caret movement, selection, and an IME marked range SHALL NOT splice a non-empty inline reveal group into the paragraph flow. Visible prose, styled runs, link labels, and rendered atoms SHALL keep the same line breaks they have when unfocused. `MarkdownDocument.text` SHALL remain the only editable representation. Toggling the preference, or opening and dismissing an off-flow editor without confirming it, SHALL NOT change document text, document version, dirty state, undo history, or derived Markdown caches.

An inline group whose visible text is empty and that contains the caret or the IME marked range SHALL still be revealed, so a freshly auto-paired delimiter remains visible until it has visible content.

While the preference is off, non-visible source SHALL be edited only through surfaces that do not participate in line breaking:

- An inline Markdown link or a simple HTML anchor (`<a>` with only `href` and an optional `title`, text content, and no nested tags) SHALL open the link editor from the Insert Link command or the link icon in the context menu opened on its rendered label. A reference-style link, an angle-bracket autolink, or another exactly mapped anchor whose form requires its full authored syntax SHALL open the exact-token editor from the context-menu link icon. Arrowing through a link or clicking its label SHALL place the caret and SHALL keep the link editor closed. Holding the platform secondary modifier and clicking the label SHALL open the resolved destination. Link labels SHALL render without trailing action icons. Confirming a Markdown link SHALL write one Markdown link. Confirming a simple HTML anchor SHALL write an HTML anchor of the same shape and SHALL NOT rewrite it as Markdown.
- Inline math SHALL stay a rendered atom. A pointer click on that atom SHALL open a floating payload editor for the delimiter-free formula. Confirming SHALL replace the payload inside the existing delimiters as one source edit. A pointer click outside that editor SHALL dismiss it without changing document text or version.
- An escape, a decoded entity, an emoji shortcode, a `<br>`, or any other supported inline-HTML element that is not a simple anchor SHALL stay rendered. A pointer click on that atom SHALL open a floating editor containing the exact authored token. Confirming SHALL replace that exact source range. A pointer click outside that editor SHALL dismiss it without changing document text or version. Backspace or Delete on an escape, entity, emoji shortcode, or `<br>` atom SHALL remove the whole authored token in one source edit.
- Emphasis, strong, strikethrough, inline code, highlight, superscript, and subscript SHALL stay styled. Their visible characters SHALL remain editable through the display-to-source mapping. Adding or removing their markers SHALL stay on the existing format commands.
- Inline images SHALL NOT splice their tag or `![...](...)` source into the line on caret entry. The existing image source toggle SHALL remain the control that shows that source.

TOC tokens, code fences, display and fenced math, diagrams, tables, front matter, and HTML blocks SHALL keep their existing reveal and editor behavior while the preference is off. Source, Split, and Read modes SHALL be unchanged.

Historical scenario titles below use the old hiding preference polarity. Their conditions use the current positive setting.

#### Scenario: Preference off still reveals the active inline group
- **WHEN** Show syntax markers while editing is on and the caret enters `**bold**` in a Visual Edit paragraph
- **THEN** the complete `**bold**` source is shown in the line
- **AND** the rest of the paragraph stays rendered

#### Scenario: Preference on keeps a styled run from changing line breaks
- **WHEN** Show syntax markers while editing is off and the caret enters strong, emphasis, strikethrough, or inline-code content
- **THEN** the markers stay hidden and the run keeps its visual style
- **AND** the paragraph's line breaks match the unfocused rendering
- **AND** document version and derived Markdown caches stay unchanged

#### Scenario: Preference on keeps an HTML anchor from wrapping the line
- **WHEN** Show syntax markers while editing is off and the caret enters the label of an inline `<a href="…">` on a line of several such anchors
- **THEN** the label stays rendered without the surrounding tag or destination in the line
- **AND** the other anchors on that line stay on the same line

#### Scenario: Arrowing through a link does not open the editor
- **WHEN** Show syntax markers while editing is off and the user moves the caret through a rendered link label with the keyboard
- **THEN** the link editor stays closed
- **AND** the link syntax stays out of the line

#### Scenario: Primary click places the caret in a rendered link
- **WHEN** Show syntax markers while editing is off and the user clicks a rendered link label without modifiers
- **THEN** the caret moves to the label and the link editor stays closed

#### Scenario: Explicit edit opens the link editor for a simple HTML anchor
- **WHEN** Show syntax markers while editing is off and the user activates the link icon in the context menu opened on the rendered label of `<a href="guide.md" title="Guide">Guide</a>`
- **THEN** the link editor shows the label `Guide`, the URL `guide.md`, and the title `Guide`
- **AND** confirming without changes leaves the authored HTML bytes unchanged

#### Scenario: Right-click editing targets the rendered link under the pointer
- **WHEN** the user right-clicks a rendered link label and activates the link icon with Show syntax markers while editing off
- **THEN** the editor opens the clicked link even if the document caret or selection is elsewhere
- **AND** the selection, document version, and derived cache remain unchanged until the user applies an edit

#### Scenario: A reference-style link uses the exact-token editor
- **WHEN** the user activates the context-menu link icon on the rendered label of `[Guide][docs]` with Show syntax markers while editing off
- **THEN** the draft contains the complete `[Guide][docs]` use and leaves the shared definition untouched

#### Scenario: Confirming a simple HTML anchor preserves HTML
- **WHEN** the user changes that anchor's URL in the link editor and confirms
- **THEN** the source range is replaced by an HTML anchor with the new URL, the same label, and the same title
- **AND** the replacement is not a Markdown `[label](url)` link
- **AND** one Undo restores the previous anchor bytes

#### Scenario: A nested HTML anchor uses the exact-token editor
- **WHEN** Show syntax markers while editing is off and the user activates editing on `<a href="https://example.com"><img src="b.png" alt="B"></a>`
- **THEN** the editor presents the complete authored tag slice
- **AND** confirming a changed slice replaces only that range
- **AND** canceling leaves the slice byte-for-byte unchanged

#### Scenario: Clicking inline math opens the payload editor off the line
- **WHEN** Show syntax markers while editing is off and the user clicks a rendered inline formula
- **THEN** the formula remains rendered in the paragraph
- **AND** a floating editor shows the delimiter-free payload
- **AND** confirming replaces the payload inside the existing `$` delimiters as one source edit

#### Scenario: Empty auto-pair stays visible
- **WHEN** Show syntax markers while editing is off and Markdown auto-pair inserts an empty `**` pair with the caret between the markers
- **THEN** those markers are visible until the group has visible text
- **AND** after the user types a visible character, the markers leave the line and the character stays styled

#### Scenario: Deleting a decoded entity removes the whole token
- **WHEN** Show syntax markers while editing is off and the caret is on a rendered `&amp;` atom and the user presses Backspace or Delete
- **THEN** the complete authored `&amp;` token is removed in one source edit
- **AND** surrounding prose stays rendered

#### Scenario: IME inside styled text does not splice markers
- **WHEN** Show syntax markers while editing is off and an IME composition updates a marked range inside non-empty strong text
- **THEN** the strong markers stay out of the line
- **AND** the marked range is painted on the rendered text
- **AND** committing the composition is one undoable source edit

#### Scenario: Heading prefix reveal is unchanged
- **WHEN** Show syntax markers while editing is on and the caret is at the end of an ATX heading prefix
- **THEN** the prefix is visible until the caret moves into the title

#### Scenario: Heading prefix stays hidden during selection and copy
- **WHEN** Show syntax markers while editing is off and the caret is at the end of an ATX heading prefix
- **THEN** the heading prefix stays hidden and the first visible character stays in place
- **AND** selecting or copying the title preserves its rendered text, geometry, source bytes and undo state

#### Scenario: Image source toggle still shows image source
- **WHEN** Show syntax markers while editing is off and the caret enters an inline image
- **THEN** the image source is not spliced into the surrounding prose
- **AND** the existing image source toggle can still show the authored image span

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

#### Scenario: Ordinary grip groups fit without long text rows
- **WHEN** a writer opens a heading or prose grip
- **THEN** link, formula and image share an icon row, and copy, cut and paste use compact controls
- **AND** each icon has a localized name and a hover hint with the correct scope, all actions retain keyboard routing, and Delete stays separately labeled

## ADDED Requirements

### Requirement: Stable structural editing boundaries
With Show syntax markers while editing off, a click, keyboard movement, drag, selection, copy or marked range SHALL preserve rendered prose and the list or quote decoration. Hidden structural bytes SHALL NOT be exposed by entering the first visible character. Empty heading and list insertion points SHALL be after the prefix. Explicit source controls and conservative fallback for inexact content remain available.

#### Scenario: Start typing inside an empty formatted row
- **WHEN** the user creates an empty heading or list item in default Visual Edit
- **THEN** input lands after the prefix, Undo restores the previous content, and structural commands still operate on the complete source unit

#### Scenario: Checkbox under the caret
- **WHEN** the caret is at the first payload position of a rendered task and the writer clicks its checkbox
- **THEN** only the exact status marker is toggled once and a single undo restores it

#### Scenario: Prose cell keeps rendered formatting
- **WHEN** a writer focuses exactly mapped emphasis or a link in an ordinary table cell with syntax markers disabled
- **THEN** the visible cell text and formatting stay intact through selection and copy
- **AND** a cell containing a formula, image, footnote or uncertain mapping retains its dedicated source editor
