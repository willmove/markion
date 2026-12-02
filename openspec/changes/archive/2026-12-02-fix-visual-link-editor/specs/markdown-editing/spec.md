## MODIFIED Requirements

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

### Requirement: Visual Edit shapes ordinary linked prose
Visual Edit SHALL lay out ordinary URL and heading link prose through the source-backed shaped text surface when the block has no rendered atom, script alignment, authored HTML break, or footnote navigation tooltip requiring mixed layout. The shaped label SHALL retain source-mapped caret placement, editing, and secondary-modifier navigation.

#### Scenario: Japanese linked list wraps with its marker
- **WHEN** a Visual Edit list item contains Japanese prose and an ordinary inline URL or heading link
- **THEN** the text wraps at the available width on shaped text lines aligned with the list marker
- **AND** clicking the label places the caret in its mapped source range
- **AND** secondary-modifier clicking the label activates its destination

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
