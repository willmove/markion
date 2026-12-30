# Visual Edit Support and Engineering Contract

Markion's Visual Edit mode is WYSIWYG-first: rendering is the default presentation, and raw Markdown source is the canonical storage representation, not the default view. `MarkdownDocument.text` remains the only persisted representation — there is no second rich-text document model. A visual interaction is supported only when it can map to an exact, UTF-8-safe source mutation. Constructs whose WYSIWYG rendering is not yet implemented show their authored source as a **transitional editing affordance** and are tracked on the WYSIWYG coverage roadmap below — they are known gaps to close, not an accepted end state.

Current implementation and verification status: [project status](project-status.md), [P0–P3 final report](fluent-editing-implementation.md), and [Windows real-input evidence](verification/windows-native-input-2026-11-11.md). Historical measurements remain labeled by platform and phase.

## Support Matrix

| Construct | Normal Visual Edit presentation | Canonical editable range | Roadmap-gap trigger (transitional source view) | Required evidence |
|---|---|---|---|---|
| Paragraphs, headings (including empty ATX headings such as `##` / `###     `), list/task items (including empty items such as `- `) | Rendered direct text with reserved heading/list row height when the payload is empty. Mixed-fragment rows with math atoms or HTML images keep authored soft and hard line breaks as stacked wrap rows. | Exact inline content and structural prefix ranges | Byte-inexact or crossing parser events | Projection round-trip, formatting, structural Enter/Backspace, pointer (click, drag, double-click word selection with hidden-marker edge exclusion), IME, undo, mixed-layout line stacking, empty-heading/list placeholder height |
| Mixed blockquote flows (paragraph/list/task leaves and GFM tables) | Ordinary rendered rows inside one quote boundary; no recursive editor | One disjoint leaf range plus exact per-line quote-marker ranges and optional inner list prefix | Overlapping ownership, ambiguous marker partition, or byte-inexact inline events | Intro/list/outro order, complete non-overlapping coverage, independent prefix reveal, quoted structural editing, stable identity |
| Emphasis, strong, strike, inline code, links (including angle-bracket autolinks), highlight, super/subscript, inline math, backslash-escaped ASCII punctuation, decoded HTML entity references (proven named table, including multi-codepoint names), supported inline HTML (`em`/`i`, `strong`/`b`, `s`/`del`/`strike`, `code`/`kbd`/`samp`, `mark`, `sub`, `sup`, `u`/`ins`, `span`/`font` colors, `a` links, `br`, inert metadata and bounded inline styles) | Rendered with optional local source reveal. link labels, footnote labels, and atoms stay on the logical line that owns the construct, and Ctrl/Cmd-click opens a link or footnote destination; escapes hide the backslash byte, entity runs render the decoded character(s) while the complete authored `&…;` token stays hidden until reveal, and HTML tags stay hidden markers whose styles compose with Markdown formatting (`<br>` is an atomic line-break run). Unknown or unpaired inline HTML stays as inert conservative atoms in the same mixed row | Smallest complete proven syntax group (`\X` pair, complete `&…;` entity token, full open-tag…close-tag element, or `<url>` / `<email>` autolink) | Malformed, overlapping, or ambiguous syntax; entity references outside the proven decode tables; escapes or inline HTML outside the byte-proven subset | Reveal-group containment, caret affinity, cross-run selection, UTF-8 input, mixed-layout line stacking, escape gap-splitting, entity decode-table parity with the parser, HTML pairing/demotion, `<br>` atomic boundaries, autolink reveal |
| Ordinary fenced code | `VisualBlockEditor::Code`: highlighted payload editor with fences hidden; when **Allow code folding in Visual Edit** is on (**Preferences → Appearance**, default off), a localized Fold/Expand control changes tab-local presentation, and explicit navigation or input into the payload expands it; the language label is hidden while the pointer is outside the fence and the fence does not own the caret, and appears as an explicit click-target chip over the first info-string token (localized placeholder for bare fences) while hovered or caret-owned | Payload only; opening fence, info string, and closing fence are immutable metadata — except the first info token, which is editable through the revealed chip and commits one exact token replacement (inserted after the fence when bare). An unclosed or malformed fence keeps this editor with the payload running to the block end and an empty closing fence | Registered diagram backend | Exact fence/payload/info ranges, memoized highlights, delimiter preservation, edge handoff, language-chip reveal on hover/caret, token sanitization (no whitespace/backticks), bare-fence insertion, IME/history, non-mutating folding and navigation-triggered expansion |
| Definition list (`Term` / `: definition`) | `DefinitionTerm` row (bold) and `DefinitionDetail` rows (indented); the detail's `:` marker is a `DefinitionMarker` block prefix with optional local reveal | Term text; detail text after the marker (a loose definition's paragraphs flatten into one detail; a nested non-paragraph block ends the detail and follows it as an ordinary row) | — | Parser-range ownership (the list range is not trusted), tight/loose/multi-definition shapes, quote children, single byte owner, inline edits stay in the detail, HTML `<dl>` and bold-term DOCX/PDF/LaTeX export |
| Indented code block | `VisualBlockEditor::Code` with an `IndentedCodePayload` field: highlighted payload editor whose display hides each body line's four-column indentation; no language chip | The whole indented body; hidden indentation stays in the source, and Enter/paste re-add the block's indentation unit (tab or four spaces) to every new line | — | Parser-recorded fenced/indented kind, dedented projection/highlight alignment, indentation-preserving sanitizer, single code block after Enter/paste, dedented block transforms |
| List item with nested fenced code | The item text renders as a normal editable list row; the nested fence renders below it as the same `VisualBlockEditor::Code` payload editor, exactly once each | The item row owns only its direct text (its source range ends at the nested block start); the code editor owns the complete authored fence including list indentation | Unclosed/ambiguous nested fence (lenient closing scan requires the opening fence indented 4+ and a uniformly indented payload); blockquote/HTML constructs nested in items keep their existing presentation | Document-ordered disjoint block stream, contiguous coverage without unsupported islands, no duplicated text, exact caret positions at the partition boundary, guard against fence-like payload lines |
| Display/fenced block math | `VisualBlockEditor::Math`: rendered formula plus LaTeX payload editor; Pending/Error keep that editor with the payload forced open until Ready | LaTeX payload only; delimiters remain authored; fallback payload is the complete authored span when the delimiter split fails | Inline-only/ambiguous form | Valid/invalid/pending render, delimiter preservation, CJK/emoji IME geometry, one-action undo, no source-island fallback on Pending/Error |
| Inline Markdown image | Image-only paragraphs keep the bounded preview, caption, missing-resource placeholder, and focused replace/width/alignment controls (integer 10–100% plus a drag-resize handle on exactly mapped inline images). A paragraph, heading, quote, or list item that **mixes** `![...](...)` with other prose (including leading same-line `![img](url)trailing` and `text ![img](url) more`) keeps the image as an inline atom on the same visual line as adjacent text, matching Read / Split Preview; focused caret reveals the authored `![…](…)` bytes. A block-level image with a proven exact span — inline `![alt](url)` or single-line reference `![alt][label]` / `![alt][]` / shortcut `![alt]` — additionally carries the collapsible-source chrome: hover `</>` expands one monospaced payload over the complete authored span above the image, and an unloadable destination forces the payload visible; data-URI payloads render as one atomic, chip-styled size-labeled summary token (`…{size}…`) that edits as a single unit while the structural syntax stays verbatim — the same shared token covers raw-HTML block payloads, source-island fallbacks, focused table cells, caret-revealed inline image/`<img>` runs, and revealed link destinations. Width/alignment controls stay gated on `inline_image_at` (inline destinations only) so reference spans are not rewritten to `![alt](url)` | Complete authored image source for a standalone image row (inline or single-line reference); mixed atoms own the `![…](…)` bytes inside the parent prose row | Angle-bracket-only destination, multiline, malformed form, or stale/ambiguous exact-image target on a standalone image-only row (such rows show no source toggle and keep the island fallback) | Source coverage, mixed inline atoms (no-blank-line, same-line, leading same-line, multiple images), quoted/heading/list-item leaves, blank-line-separated and image-only cases, caption and presentation, broken/local/remote image, whole-span payload edit as one exact replacement, forced expand on load failure, UTF-8, and one-edit undo; data-URI elision on every surface via the shared scanner (token boundaries, atomic replacement/deletion, fingerprint-based forced expand, collapsed-frame zero span work, HTML/inline/island/table-cell coverage); reference-style block images keep the picture when focused |
| Contextual inline formatting and links | Selection toolbar for bold, italic, inline code, and links; focused URL/title link editor. A non-empty selection fully inside one Visual Edit table cell uses the same context-menu group | One non-empty selection inside one proven editable inline run, one complete exact inline-link source, or one table cell source range | Cross-run selection, conservative/malformed syntax, stale document version/range, reference-style link, or a selection that crosses a `|` / cell boundary | Presentation-only version stability, exact UTF-8 range, URL/title escaping, confirm/cancel, IME input, one-edit undo/redo, and in-cell Bold wrap |
| Slash commands and block transformations | Localized filtered slash palette; focused-row Turn Into menu for Text, H1-H6, bulleted/numbered/task list, quote, fenced code, divider, and table | Versioned slash-query line or one validated `VisualBlockId` plus exact source range | Stale version/range, source island without a proven payload, nested list ownership, multi-row quote group, or overlapping source | Keyboard/pointer palette, Escape dismissal, UTF-8/CRLF templates, exact prefix/payload preservation, IME query input, and one-edit undo/redo |
| Block selection, duplicate, delete, and reorder | Text/block selection via Esc or grips; Shift+arrows/Shift+click extends; copy/delete and keyboard or grip movement act on the selected source units, with edge autoscroll during drag | Complete newline-safe units, including full list subtrees with nested code and quote groups; one checked EditTransaction per command; undo restores selection bookmarks | Stale document/version, overlapping or ambiguous ownership, self/descendant drop, or unsupported island | Exact UTF-8/CRLF source, multi-block and subtree copy/delete/move, text+HTML clipboard, dependency-safe drops, pointer/keyboard equivalence, one-step undo/redo and cache identity |
| GFM table | `VisualBlockEditor::Table`: direct cells plus rectangular/full-row/full-column selections, TSV+HTML copy, clear and matrix paste; final-cell Tab appends a body row. Row/column tools and column-width drag remain interaction-gated; ragged rows keep padded insertion editors | Proven cell field for ordinary edits; minimal source replacements for existing-cell matrix operations; structural writeback only when missing cells must materialize or table structure changes. Widths persist as an absorbed `<!-- markion-cols:N,N -->` comment | Unparseable or stale targets, ambiguous table boundaries, nested/quoted operations without exact source proof; GFM merged cells and arbitrary block-valued cells are outside scope | Escaped pipes, Unicode/CRLF, rectangle/axis selection, TSV/HTML, matrix paste, final-cell row append, alignment/width preservation, viewport stability on clear/undo, ragged cells, IME and one-action history |
| Horizontal rule | Passive rendered rule | Exact block boundary through ordinary navigation/format commands | N/A | Source coverage and navigation tests |
| In-document `[TOC]` / `[toc]` | Live nested outline from the per-version heading cache; Visual Edit reveals the authored token above the list while the block owns the caret | Exact `[TOC]` paragraph range; clicks jump via outline navigation and must not bump document version | List-item `[TOC]`, fenced code, or other non-paragraph constructs stay ordinary text | Derivation (no leftover paragraph), list-item unchanged, GPUI TOC click without mutation |
| Footnote reference hover | Presentation-only tooltip with the matching definition text in Read, Split Preview, and Visual Edit; Visual Edit jumps with Ctrl/Cmd-click on the label | None (hover is not an edit); Ctrl/Cmd-click still uses the definition block range | Unresolved labels omit the tooltip | Tooltip wiring without version change; unresolved labels have no tooltip |
| In-document `#fragment` / `{#id}` heading links | Bare `#anchor` destinations jump like the outline panel (Unicode-preserving slugs, authored `{#id}` wins, `hello` / `hello-1` uniquify); Visual Edit opens them with Ctrl/Cmd-click and does not show a `#` icon | None for a successful jump; unmatched fragments keep URL-open behavior | HTML-block `<a href="#">`, cross-file `other.md#heading` | CJK titles, authored ids, duplicate titles, GPUI `#hello` click without mutation |
| Blank lines and trailing whitespace | A single newline between blocks is paragraph spacing and stays a click/arrow caret target; further newlines and leading or trailing authored blank lines are body-height rows. The empty end-of-document insertion row does not add a body line. Click is caret placement only (no inserted newline). Typing into a separator grows a body line and moves following content down | Exact whitespace range | N/A | Gap click/arrow without version change; separator height tracks paragraph spacing; extra blank lines keep body line height; no pointer-created phantom edits |
| Mermaid/registered diagrams | Rendered diagram image plus its source payload editor | Payload only; the complete fence is immutable metadata | Unclosed/ambiguous fence | Registry classification, source preservation, async/cache/version isolation |
| Inline raw-HTML `<img>` in prose | Rendered image atom in the inline flow (same loader as preview: local/remote/data-URI) with progressive source reveal of the complete tag | Complete byte-exact `<img …>` tag | A non-tag/partial/multi-tag slice, missing `src`, or GFM table-cell context (pipe-table cells keep flattened alt/URL text, matching Read mode) | Exact tag ranges, reveal-on-focus/restore-on-blur, no whole-block island, claim/preload/eviction parity with block-level images |
| Raw HTML blocks (including `<img>`) | Rendered through the shared HTML-parts pipeline (text, images, tables with content-proportional `rowspan`/`colspan` columns, headings, lists, `pre`, alignment/color/underline). Consecutive images in the same flow wrap as an aligned group. Raw HTML flows without an outer editor border. `VisualBlockEditor::Html` provides a collapsible source payload for the full authored block. | Complete authored block | Overlapping ownership or a failed HTML-parts parse | Exact source preservation, preview/export behavior, nested list/quote HTML images, per-line text and badge alignment across all three rendered modes, borderless layout and source expansion without document changes |
| Other inline HTML | Inert conservative atoms (verbatim tag source) in the mixed prose row; no whole-block island | The authored tag range | N/A (unknown tags stay atoms; YAML front matter is a separate construct) | Mixed-layout focused and unfocused, unpaired tags do not island the paragraph |
| YAML front matter | `VisualBlockEditor::FrontMatter`: collapsible document header (localized YAML label plus parsed `title` when present) over the complete authored `---` / `...` span | Complete authored header including opening and closing delimiters | TOML/JSON front matter is not detected | Exact source preservation, valid/invalid YAML stays the payload editor (not an island), title in collapsed chrome, expand/hover without version change |
| Unsupported or malformed constructs | Transitional source view over the complete containing range, using the same lightweight island chrome | Complete containing source range | Exact mapping cannot be proven | Lossless source-mode round-trip and no guessed mutation |

### GFM table cell navigation and empty-cell coverage

Visual Edit registers every painted cell's navigation geometry, then scopes
wrapped-line and Home/End targets to the active cell. Up/Down at a cell's line
boundary enters the same column in the adjacent logical row, including empty
cells and the header; only the table's outer row boundary hands off to the
adjacent visual block. Shift-Up/Down uses the same targets. The Markdown
delimiter row never becomes a navigation stop.

Empty cells use a display-only blank mapped to their existing source insertion
offset, so they paint a caret without adding Markdown bytes. The cell interior
and padding accept pointer placement; text clicks keep precise hit testing and
table grips/resize controls keep their own handlers.

GPUI regressions `visual_table_vertical_arrows_preserve_columns_and_empty_rows`,
`visual_table_empty_cells_click_paint_compose_and_undo`,
`visual_table_wrapped_and_selection_navigation_stays_in_column`, and
`visual_table_padding_fallback_preserves_precise_text_clicks` cover the reported
three-column Markdown sample, LF/CRLF, consecutive empty rows, empty headers,
caret ownership/bounds, wrapping, Tab/Shift-Tab, CJK/emoji composition, undo,
precise text versus padding clicks, source preservation and shared cache reuse.
These are automated layout/input checks; no manual app smoke test is implied.

### GFM table cell math coverage

Inline and `$$` display math inside native Markdown table cells render through
the same offline typesetting and bounded math cache as prose in Read, Split
Preview, and Visual Edit. Render requests walk every header and body cell, so an
expression shared with a paragraph reuses one cache entry. An unfocused Visual
Edit cell shows each ready formula as a baseline-aligned atom in its mixed
layout beside text, images, and authored line breaks; a formula whose render is
pending or has failed keeps its exact authored source in place. A focused cell with a formula, image, footnote or uncertain mapping keeps
its whole-cell source editor. An ordinary cell with an exact mapping retains
rendered emphasis and links while the caret is inside it by default.

Each cell formula atom resolves a plain click to its authored leading or trailing
`$` boundary, Shift/Alt clicks go through the rectangular cell-selection gate,
and a double-click selects the complete authored expression. Rendering and
pointer interaction never mutate document text, version, dirty state, undo
history, or the per-version derived caches. Up/Down and Tab still treat a
formula-only cell as a navigation stop. An atom wider than its cell scales down
proportionally to the cell's content width in every surface, so a wide table in
a narrow Split Preview pane never paints a formula over its neighbor.

GPUI regressions `table_cell_math_is_requested_and_shares_the_prose_cache_entry`,
`table_cell_math_copy_keeps_authored_syntax`,
`table_cell_math_renders_in_read_and_split_preview`,
`table_cell_math_renders_in_visual_edit`,
`table_cell_math_click_resolves_to_authored_boundaries`,
`table_cell_math_mixes_with_text_and_images_and_keeps_column_navigation`, and
`table_cell_math_narrows_with_its_cell_instead_of_overflowing` cover request
collection and cache sharing, source-preserving copy, all three surfaces,
source reveal with the preference off and on, boundary clicks, double-click,
Shift-click, mixed text/formula/image cells, a formula-only cell, Up/Down/Tab
traversal, and proportional scaling inside a narrow cell. These are automated
layout/input checks.

### Caret source-line boundary regression coverage

Terminal LF/CRLF stays with the preceding heading or paragraph. Visual Edit
represents the following empty line with an explicit EOF insertion row; trailing
whitespace rows count the EOF line separately. Pointer placement, caret height,
Up/Down navigation, and whitespace row height share the same line mapping.
CRLF targets stay before CR or after LF, never between the two bytes.

The regression `visual_terminal_caret_matches_source_line` checks the reported
bare-heading case together with empty headings, Unicode prose, emphasis, links,
lists/tasks and quotes: painted positions, source-mode round trips, clicking,
Up/Down, IME composition, undo, and per-version cache identity.
`visual_terminal_blank_rows_keep_pointer_and_arrow_targets` covers consecutive
blank lines with spaces under both LF and CRLF. Model tests retain exact source
coverage and verify the EOF row independently of quoted content.

Related audit repairs cover bare list prefixes without trailing spaces, quoted
headings incorrectly creating a separate blank prefix row, missing carets at
hidden link boundaries, duplicate carets at mixed-fragment endpoints, and Up
skipping a list's text from its terminal blank line. Mixed prose resolves one
caret owner through the full projection while retaining every fragment's
navigation geometry. Superscript/subscript offsets share the parent body row
for navigation while hit tests retain the actual glyph coordinates.
These are automated GPUI layout/input checks; they are not
an exhaustive manual audit of every Markdown construct or platform IME.

Validated on Windows, 2026-09-17: `cargo test --no-fail-fast` passed 649 library
tests and 622 application tests (3 pre-existing ignored tests). Formatting,
diff whitespace checks, and strict OpenSpec validation also passed.

### List-tail whitespace regression coverage

Unquoted list tails preserve whitespace in source order, including blank lines
containing spaces or tabs. The projection keeps each line ending separate from
horizontal whitespace, preserves CRLF source ranges, and omits only the final
separator owned by a following block. Rendering does not normalize source text.

`list_whitespace_tail_preserves_lines_and_source_positions` checks top-level and
nested unordered, ordered and task lists with plain, bold, code and link content,
LF/CRLF, mixed whitespace-only lines, EOF and following paragraphs. It checks
exact mappings and cache reuse. `visual_nested_list_whitespace_enter_pointer_and_undo`
checks continued and exited nested items, repeated Enter, painted caret rows,
pointer placement, Unicode input and exact undo restoration.

Validated on Windows, 2026-09-17: `cargo test --no-fail-fast` passed 650 library
tests and 623 application tests (3 pre-existing ignored tests). The new mapping
matrix covers 144 combinations and the GPUI test covers 16 interaction cases.
Formatting, diff whitespace checks and strict OpenSpec validation passed.

### Inline HTML and imported TOC regression coverage

`<u>` and `<ins>` now use the existing underline style, including nested Markdown,
links, headings, list items, blockquotes, and GFM cells. The five Chinese TOC links
are covered by `inline_html_toc_links_render_and_reveal_exactly`: labels, page
spacing, anchor destinations, full source reveal, UTF-8 round trips, and cached
block reuse. `visual_inline_html_underline_reaches_painted_highlights` verifies
that underline and bold reach the GPUI paint styles.


Shared inline semantics now also cover `span`/`font` colors (`#rgb`, `#rrggbb`,
`rgb(r,g,b)`), `a href` (including images), `kbd`/`samp`, neutral containers,
and inert metadata. Bounded inline CSS supports color, bold, italic, underline
and line-through. Text and styles agree across paragraphs, headings, lists,
quotes, GFM cells, HTML blocks and HTML cells. Each HTML cell resets its state.

Super/subscript use 75% glyph size and a font-metric-based baseline shift in
Read and Visual Edit, including table cells. Source reveal returns to ordinary
text geometry. GFM cells retain their existing whole-cell source reveal on
focus; images in these cells retain the existing alt-text presentation.
Leading, repeated and trailing `br` tags reserve individual rows of real height.

`src/inline_html_tests.rs` covers semantic/context parity, colors, links and
linked images, exact reveal, UTF-8, cache identity, literal forms and cell
isolation. GPUI `inline_html_*` tests cover script bounds, pointer entry, CJK/
emoji composition, undo and empty-line geometry. Manual fixture:
[`fixtures/inline-html-parity.md`](fixtures/inline-html-parity.md).

This is a bounded Markdown renderer: class stylesheets, browser DOM/CSS layout,
JavaScript/event attributes and arbitrary CSS declarations are not interpreted.
Visual Edit preserves unsupported or malformed inline tag bytes conservatively.

Authored `\*\*` and `\<u>` remain literal text, as do entity-encoded tags and tags
inside code spans. Matching HTML elements require the same case-insensitive tag
name: `<em>x</i>` is malformed even though both names imply italic. Unpaired or
crossing elements retain all tag bytes, including tags already matched before
the pairing error was discovered.

Remaining limitations: arbitrary inline `<span style=...>` and `<a href=...>`
wrappers remain inert source atoms; CSS is not interpreted in this inline path.
Read/Split mixed Markdown prose still flattens inline HTML style tags instead of
carrying their styles (standalone HTML blocks use the richer shared HTML-parts
renderer). These are separate coverage gaps from the repaired Visual Edit path.

## WYSIWYG Coverage Classes

Every user-visible construct belongs to exactly one of three classes:

1. **Rendered WYSIWYG** — shown in its rendered form. Dedicated field/payload editors (fenced code payload plus the hover/caret-revealed info-token chip, block math including Pending/Error, diagrams, Markdown and inline-HTML images with the collapsible whole-span source toggle above the image — including single-line reference-style block images, GFM tables with cell editors including ragged rows, YAML front matter via `VisualBlockEditor::FrontMatter`, HTML blocks via `VisualBlockEditor::Html`) are the rendered form of their constructs. Covers prose rows, headings (including empty ATX headings), lists/task items (including empty items), blockquote flows, GFM alerts, horizontal rules, whitespace rows, footnote definitions/references (including hover preview of the definition), in-document `[TOC]` widgets, `#fragment` heading jumps, link reference definitions, and HTML blocks (shared pipeline plus collapsible source payload).
2. **Optional local reveal** — rendered by default. With the preference enabled, the caret reveals the smallest exact source group. Covers emphasis, strong, strikethrough, inline code, highlight, super/subscript, links (including reference-style and angle-bracket autolinks), inline math, backslash escapes, decoded HTML entity references (proven named table, including multi-codepoint names), `:shortcode:` emoji tokens, the supported inline-HTML subset (style pairs with ignorable `class`/`id`/`clear`, `<br>`, inline `<img>`), inert unknown inline-HTML atoms, structural prefixes, and heading attributes.
3. **WYSIWYG coverage gap** — currently shows authored source as a transitional affordance; tracked on the roadmap below until a change closes it.

The old five-class taxonomy folded its "dedicated editor" class into rendered WYSIWYG and reclassified "source island" as roadmap gaps.

**Show syntax markers while editing** (`show_syntax_markers`) defaults to off. This includes reset, missing or invalid settings and upgrades from either value of `stable_visual_inline`. Older versions always saved that value, so users who want local reveal should opt in once. Turning it on reveals the local group at the caret and prefixes of headings, lists, tasks and quotes. With the default setting, moving, composing, selecting and copying keep those markers hidden. Empty auto-pairs can still show an input hint. Arrow keys step through visible prose and empty headings and lists accept text after their prefix.

Right-click a link label and use the link icon to edit its fields or exact token. Inline math has a payload editor. Escapes, entities, emoji shortcodes, `<br>` and other supported inline HTML have an exact-token editor. Fences, diagrams, display math, front matter, HTML blocks and complex cells keep their dedicated editors. Ambiguous mappings keep a source-backed fallback. The ordinary block handle groups link, formula and image insertion on one row. Copy, Cut, Paste, Duplicate, Move up and Move down share a second row. Hover for a localized description. Delete remains labeled.

## WYSIWYG Coverage Roadmap

Prioritized open gaps (reviewed 2026-11-13; each closes via a future change citing the `WYSIWYG coverage roadmap` requirement):

| Priority | Construct | Current rendering | Target class | Effort | Implementation seam |
|---|---|---|---|---|---|
| 4 | Multiline/malformed images | Renders unfocused when the parser classifies them; focused → island | Rendered | Medium | `src/inline_edit.rs` (`proven_single_line_image_span`); angle-bracket-only and multiline forms still refuse the editor |
| 12 | Residual gap bytes between known blocks | Lightweight Unsupported island (catch-all) | Closed construct-by-construct | — | `src/visual.rs:857-892` |

Closed in `add-definition-lists`: GFM-style definition lists (former gap 9) parse, render bold terms and indented definitions in Preview/Read/Visual Edit, and export through HTML `<dl>` and the built-in DOCX/PDF/LaTeX writers.

Closed in `close-visual-code-block-gaps`: indented code blocks (former gap 2) get a payload editor that hides the per-line indentation and re-adds it on Enter/paste; unclosed or malformed fenced code (former gap 3) keeps its payload editor running to the block end.

Closed in `close-visual-edit-high-freq-gaps`: YAML `---` front matter (former gap 1) is a collapsible document header; single-line reference-style block images (former gap 4 reference path) keep the picture and whole-span payload when focused; ragged GFM tables (former gap 5) keep padded cell editors; display/fenced math Pending/Error (former gap 11) stays on the math payload editor.

Closed in `add-visual-toc-footnotes-anchors`: in-document `[TOC]` (former Typora-muscle-memory gap) renders a live outline; footnote references show a definition tooltip on hover; bare `#fragment` links and authored `{#id}` heading ids jump in-document instead of calling the platform URL opener.

Closed in `add-visual-edit-typing-loop`: task-list checkbox click (former gap 7) toggles `[ ]`/`[x]` on the Visual Edit glyph; unfocused `:shortcode:` tokens render as emoji glyphs with progressive source reveal.

Closed in `keep-empty-structure-visual-and-soften-islands`: empty ATX headings and empty list items (former gap 10) stay rendered with prefix reveal; remaining source islands use lightweight chrome instead of a padded bordered card.

Closed in `improve-visual-edit-html-rendering`: unsupported inline HTML (former gap 6) is mixed inert atoms; angle-bracket autolinks (former gap 8) share link reveal; residual named/multi-codepoint entities (former gap 13) decode through the proven tables.

Reviewed divergences (deliberate, not gaps): bare-URL autolinking remains Preview-only (`src/parse.rs` extended-inline vs Visual Edit `visual_markdown_options`); GFM *pipe*-table cells that contain HTML `<img>` stay flattened to alt/URL text (Read-mode parity). HTML `<td>`/`<th>` images and links render through the HTML-parts table grid. `:emoji:` shortcodes now render on both Preview and unfocused Visual Edit.

### List Enter and blank-row regression coverage

Unquoted list items preserve trailing source line endings as visible rows. An
Enter continues the list; Enter on an empty item removes its marker while keeping
the blank row and caret visible. Further Enter presses advance the caret. The
separator before a following block is counted once, and CRLF maps to one visible
line break. Mixed content such as links retains a source-backed empty-row caret
anchor. This does not change source ownership or document-version cache rules.

`list_blank_line_projection_is_source_backed_and_cached` checks newline counts,
UTF-8/CRLF mapping and cache reuse. GPUI tests
`visual_list_enter_creates_visible_row_and_moves_caret`,
`visual_list_pointer_enter_exit_and_typing_keep_visible_caret`, and
`visual_list_link_tail_blank_row_has_caret` exercise actual caret geometry,
first/middle/last unordered, ordered and task items, repeated Enter, pointer
placement, CJK/emoji composition, undo and link-containing rows.

## Source-Range Invariants

Every derived range must:

1. Be contained by the current canonical document and start/end on UTF-8 boundaries.
2. Be contained by its owning `VisualBlock`; direct fields and delimiter metadata must not overlap unrelated source.
3. Round-trip to the intended authored slice, including CRLF, indentation, blank lines, escaping, and final-newline semantics.
4. Move only through a consecutive `SourceEdit` chain or be rebuilt by the full-derivation fallback.
5. Reject a `VisualBlockEdit` when document version, `VisualBlockId`, field metadata, or replacement policy is stale.
6. Preserve exact post-edit selection/marked ranges after sanitization or table reformatting.

For blockquotes, the container owns no visual row. Its ordered paragraph/list
children partition the quote source into disjoint rows, while structural-only
`>` separator lines become quote-context whitespace rows. Quote markers and an
inner list/task marker are separate reveal and edit layers: Enter continues the
combined structure, and Backspace removes the inner layer before the quote.

Interaction-only state such as focus, hover, selection, caret affinity, layout geometry, Tab traversal, and scroll position must not change the document version or invalidate per-version derived caches.

## Parser Ownership

- `pulldown-cmark` in the root document model owns semantic Markdown classification.
- Visual Edit uses the same semantic extensions but disables smart punctuation
  for its source-backed inline projection. ASCII quotes and dash sequences stay
  byte-identical and editable there; Split Preview, Read, HTML/LaTeX/DOCX export,
  and other presentation parsers retain smart punctuation.
- `src/visual.rs` proves byte boundaries only inside an already-classified preview block. It must return no direct metadata when round-trip proof fails.
- `src/table.rs` owns the shared GFM table range, parse, format, and mutation rules used by source commands and Visual Edit.
- `src/inline_edit.rs` owns the narrow exact parser and serializer for inline links and images. It accepts only complete byte-proven inline forms and returns no mutation target for reference, multiline, angle-bracket, escaped, or otherwise ambiguous syntax.
- `src/block_edit.rs` owns slash-query recognition, canonical block templates, validated structural transforms, and the shared newline-safe source-unit operation used by duplicate/delete/button move/drag drop. It is GPUI-free and validates complete list-subtree and quote-group source units; it refuses stale, overlapping, self-descendant, or ambiguous targets.
- `src/storage/resources.rs` owns managed image naming, collision/content reuse, copying, and safe workspace-relative Markdown URLs. The canonical document still contains only Markdown text and never stores a parallel image object.
- `crates/markdown` owns its GPUI-free parser/AST and exporter contracts. It does not own a parallel Visual Edit mutation model.
- Exporters consume canonical Markdown semantics; a widget never mutates an exporter model, preview block, image object, or math cache directly.

A new boundary helper must not become a second document parser. Prefer an exact, narrow recognizer plus source-island fallback over broader guessed support.

## Structured selection and local derivation

`src/selection.rs` owns GPUI-free text/block/cell selection, exact clipboard projections, and checked edit transactions; `src/app/structured_editing.rs` binds them to pointer and keyboard interactions. Selection and code folding alone do not change document version. Structural commands capture one semantic undo step, preserve exact source bytes outside the replacement, and validate document identity, version, block targets and UTF-8 boundaries. List indentation changes the entire subtree; converting a middle quote paragraph to text splits its surrounding quote containers.

Source-mapped regions retain shared visual slices and rich-text payloads. Local edits rebuild changed regions and relocate reused suffix ranges; uncertain global semantics retain the full-derivation fallback and debug/test oracle. ChangeSet invalidation preserves only proven unaffected geometry; large-document search publishes background results only for the matching document/version/query. This is bounded reuse, not constant-cost editing for every Markdown shape.

The [advanced fixture](fixtures/visual-p3-smoke.md), `src/app/advanced_editing_tests.rs`, model differential tests, and the linked Windows evidence cover these paths. macOS/Linux cross-application clipboard and complete native editing matrices remain pending.

## Verification Layers

- Pure document tests: exact ranges, escapes, stale edits, table reflow, full/source round-trips.
- Differential/property tests: randomized UTF-8 edits and incremental output versus a fresh full derivation.
- Rendered GPUI tests: projection, caret/selection, keyboard handoff, platform input, IME bounds, undo/redo, mode switching, multi-tab isolation, and virtualization.
- Workspace tests: parser, diagram, exporter, and doctest compatibility.
- Deterministic performance tests: parsed/reused-region counters, stable IDs, shared `Arc` identity, and bounded dirty-region work.
- Informational benchmark: `cargo run --release --example bench_large_doc`. Timing is diagnostic and is not a merge threshold without dedicated benchmark hardware.

## Quality Gate

Run the complete local gate from the repository root:

```powershell
pwsh ./scripts/check-quality.ps1
```

It runs formatting, `cargo test --workspace`, and strict validation of every OpenSpec change/spec. CI runs the same gate in `.github/workflows/quality.yml`. Tests that explicitly require external network access, pandoc, or a PDF engine remain reported as ignored when their prerequisites are absent.

## Change Checklist

Every proposal that adds or changes a visual strategy must state:

- The strategy: rendered direct text, progressive reveal, dedicated editor, passive exact position, or source island.
- The semantic parser owner and the exact source-range proof owner.
- The canonical edit range, post-edit selection, escaping/normalization, and stale-event policy.
- The malformed/ambiguous fallback trigger.
- UTF-8/CRLF, pointer/keyboard, CJK/emoji IME, semantic undo, multi-tab, cache/identity, large-document, source-mode, and exporter evidence affected by the change.
- The corresponding row update in this matrix and delta spec changes.
