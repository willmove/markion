# document-typography Specification

## Purpose
Provide configurable document fonts, sizes, spacing, and inline geometry consistently across source and rendered surfaces without changing document content.

## Requirements

### Requirement: Configurable source-editor font size
The editor SHALL use a global source-editor font-size preference, expressed in logical pixels, for Markdown source text in Edit mode and the source pane of Split Preview mode. The default SHALL be 14px, the supported range SHALL be 10–32px inclusive, and the resolved size SHALL drive source text shaping, wrapping, painting, caret placement, selection geometry, line-height calculation, scroll extents, and typewriter positioning consistently.

#### Scenario: Source font size applies in source surfaces
- **WHEN** the user changes the source-editor font size while Edit mode or Split Preview mode is visible
- **THEN** the source text reflows immediately at the selected size
- **AND** caret, selection, scrollbar, focus-mode, and typewriter-mode geometry remain aligned with the painted text

#### Scenario: Source font size is global across tabs
- **WHEN** the user changes the source-editor font size and switches to another document tab
- **THEN** the other tab's source surface uses the same selected size without modifying either document

### Requirement: Configurable rendered-document font size
The editor SHALL use a global rendered-document font-size preference, expressed in logical pixels, as the body-text basis for Visual Edit, the preview pane of Split Preview, and Read mode. The default SHALL be 16px and the supported range SHALL be 10–32px inclusive. Headings, lists, block quotes, tables, code, Visual Edit surfaces (including rendered editors, progressive-reveal runs, and transitional source views for WYSIWYG coverage gaps), and inline/display math SHALL derive their text and line metrics from the resolved body size while preserving the current default visual proportions.

#### Scenario: Reading font size applies across rendered modes
- **WHEN** the user changes the rendered-document font size
- **THEN** Visual Edit, Split Preview's rendered pane, and Read mode use the selected body size on their next render
- **AND** dependent heading, list, quote, table, code, and math typography scales consistently

#### Scenario: Rendered selection and editing geometry follows the size
- **WHEN** rendered text wraps differently at a non-default rendered-document font size
- **THEN** preview selection, Visual Edit pointer placement, caret geometry, and inline editing remain aligned with the visible glyphs

### Requirement: Configurable rendered paragraph spacing
The editor SHALL use a global paragraph-spacing preference, expressed in logical pixels, as the bottom gap after rendered paragraph blocks in Visual Edit, Split Preview, and Read mode. The default SHALL be 12px and the supported range SHALL be 0–32px inclusive. Changing this preference MUST NOT insert, remove, or rewrite whitespace in the Markdown source, and MUST NOT add artificial paragraph gaps to the source editor.

#### Scenario: Paragraph spacing applies to rendered paragraphs
- **WHEN** the user changes rendered paragraph spacing
- **THEN** paragraph blocks in Visual Edit, Split Preview, and Read mode reflow immediately with the selected bottom gap
- **AND** non-paragraph block spacing retains its defined relationship to the selected typography

#### Scenario: Zero spacing does not change Markdown
- **WHEN** the user selects 0px paragraph spacing
- **THEN** adjacent rendered paragraph blocks have no added bottom gap
- **AND** the document text, dirty state, undo history, and authored blank lines remain unchanged

### Requirement: Visual Edit authored blank lines follow body line height
Visual Edit SHALL paint each authored blank-line (`Whitespace`) row at the rendered body paragraph line height derived from the rendered-document font size, one painted line per covered newline (floored at one line, capped at the existing pathological bound). Changing the rendered-document font size SHALL reflow those rows. Changing the paragraph-spacing preference SHALL NOT change blank-line row height and MUST NOT insert, remove, or rewrite authored blank lines. Typography-only reflow MUST NOT increment the Markdown document version or rebuild per-version derived caches.

#### Scenario: Blank-line height tracks rendered body size
- **WHEN** Visual Edit displays a document that contains a blank line between two headings
- **THEN** that `Whitespace` row occupies the current rendered body paragraph line height rather than a fixed 12px strip
- **AND** increasing or decreasing the rendered-document font size reflows the blank-line row on the next render

#### Scenario: Paragraph spacing does not absorb authored blank lines
- **WHEN** the user changes the paragraph-spacing preference while Visual Edit shows authored blank lines between blocks
- **THEN** those `Whitespace` rows keep body paragraph line height
- **AND** the document text, dirty state, undo history, and authored blank lines remain unchanged

### Requirement: Typography changes preserve document and cache invariants
Applying any typography preference SHALL refresh only presentation layout and measurement state. It MUST NOT mutate a document, increment its Markdown document version, recompute per-version preview/outline/stat caches, discard memoized syntax highlighting, or replace the cached document text handle solely because typography changed. When remeasurement requires resetting virtualized rows, the editor SHALL preserve the affected pane's approximate scroll position.

#### Scenario: Typography change is presentation-only
- **WHEN** the user changes any typography preference with multiple tabs open
- **THEN** every tab retains its text, dirty state, undo/redo history, selection, and derived Markdown cache identity
- **AND** visible surfaces repaint using the new typography

#### Scenario: Long-document position survives remeasurement
- **WHEN** the user changes rendered typography while scrolled within a long Visual Edit or preview/read document
- **THEN** virtualized block heights and scrollbar extents are recomputed
- **AND** the viewport remains at approximately the same proportional document position rather than jumping to the beginning

### Requirement: Configurable document font families

The editor SHALL resolve a font family per document plane from three independent slots: a **source** slot for the Markdown source editor surface, a **rendered** slot for Visual Edit, Split Preview's rendered pane, and Read mode body text, and a **code** slot for inline code, fenced code blocks, Visual Edit source islands, and reference-definition source views. Each slot SHALL resolve independently as: an explicit per-slot user preference, when set, over the active theme's font for that slot, when present, over the built-in default. The built-in defaults SHALL be the platform system UI font for the source and rendered slots and "JetBrains Mono" for the code slot, and the code slot SHALL carry a monospace fallback chain so code text never degrades to a proportional font when the primary family is unavailable. Application chrome (menus, sidebar, tab bar, status bar, panels) SHALL NOT follow any slot and SHALL keep the platform system UI font.

#### Scenario: An explicit preference overrides the theme

- **WHEN** the active theme defines a font for a slot and the user has also set an explicit font-family preference for that slot
- **THEN** that document plane renders with the preference's family

#### Scenario: Theme fonts apply when no preference is set

- **WHEN** the user has not set a font-family preference for a slot and the active theme defines a font for that slot
- **THEN** that document plane renders with the theme's family, without requiring any preference interaction

#### Scenario: Defaults apply with no preference and no theme font

- **WHEN** neither a preference nor the active theme defines a font for a slot
- **THEN** the source and rendered planes use the platform system UI font and code surfaces use "JetBrains Mono"
- **AND** ordinary prose keeps its system font

#### Scenario: Code keeps a monospace fallback

- **WHEN** the resolved code-slot family is not installed on the machine
- **THEN** code text renders with the first available monospace fallback family rather than silently degrading to a proportional font

#### Scenario: Font changes are presentation-only and re-measure layout

- **WHEN** any slot's resolved family changes, via a preference edit or a theme switch
- **THEN** every tab retains its text, dirty state, undo/redo history, selection, and derived Markdown cache identity
- **AND** layout measurements for affected surfaces recompute under the new family, including when the font size is unchanged, so cached heights keyed before the change are not reused
- **AND** the affected pane keeps its approximate scroll position

#### Scenario: Inline code follows the rendered slot

- **WHEN** the same family is explicitly selected for both code and rendered slots
- **THEN** inline code uses that shared family with the code fallback chain

#### Scenario: Inline code follows the code slot

- **WHEN** rendered and code families differ
- **THEN** inline code spans in rendered surfaces draw with the code family and a subtle padded background

#### Scenario: Chrome keeps the system font

- **WHEN** any slot is set to a family different from the platform system UI font
- **THEN** application chrome text (menus, sidebar, tab bar, preferences panel, status bar) still renders in the platform system UI font

#### Scenario: Inline identifiers near a wrap boundary

- **WHEN** a short code identifier fits on a fresh line
- **THEN** rendered prose prefers moving it as a unit and still permits long code to wrap

### Requirement: Rendered superscript and subscript geometry

Rendered superscript and subscript SHALL use a reduced font size and a raised or lowered baseline relative to surrounding text, including inside links and tables. Geometry SHALL scale with document typography. Selection, pointer placement, search highlighting, visual navigation and IME bounds SHALL use the actual shaped fragment coordinates. Revealed source SHALL use normal source presentation without mutating document state.

#### Scenario: Script glyphs move and shrink

- **WHEN** rendered text contains H followed by subscript 2 or x followed by superscript 2
- **THEN** the script glyph is smaller and respectively lower or higher than the surrounding baseline
- **AND** following normal text returns to its original baseline

#### Scenario: Script interaction remains source backed

- **WHEN** users select or focus rendered script content at different document font sizes
- **THEN** hit testing and caret/IME bounds correspond to the displayed glyphs
- **AND** source reveal and undo preserve the authored markup and UTF-8 boundaries

### Requirement: HTML structural preview uses rendered typography
HTML preview parts in Read mode, Split Preview, and Visual Edit SHALL derive heading sizes for `<h1>`–`<h6>`, list-marker metrics, and `<pre>` code-slot font size and line height from the resolved rendered-document body size, preserving the same visual proportions Markdown headings, lists, and fenced code use. Changing typography preferences SHALL NOT mutate document text or per-version derived Markdown caches.

#### Scenario: HTML heading scales with body size
- **WHEN** the user changes the rendered-document font size
- **THEN** HTML `<h1>`–`<h6>` parts in preview and Visual Edit scale with Markdown headings
- **AND** document version and derived caches remain unchanged

#### Scenario: HTML pre uses the code slot
- **WHEN** an HTML `<pre>` block is visible
- **THEN** it uses the code-slot font family and the typography metrics derived from the rendered body size

### Requirement: Reversible long-form typography preview
Appearance SHALL offer an opt-in mixed-script preview with adjustable body size, line spacing, paragraph gap and line measure. A long-form preset SHALL start at 16 logical pixels, approximately 27 pixels of leading, a 12 pixel gap and a 44 em measure. Dismissing the preview without applying SHALL preserve saved settings.

#### Scenario: Try and discard a style
- **WHEN** the writer modifies the preset and cancels or closes Preferences
- **THEN** the sample has reflected the changes and existing preferences, Markdown bytes, selection, history and derived caches remain unchanged

#### Scenario: Apply a measure
- **WHEN** the writer applies the style and restarts
- **THEN** the rendered typography and measure persist, narrow panes shrink to fit and the source font size and interface zoom retain their previous values

### Requirement: Compact rendered rhythm

Rendered surfaces SHALL limit redundant heading spacing and use a slim neutral rule for ordinary quotes.

#### Scenario: A quote separates two instructions

- **WHEN** a plain blockquote precedes a heading
- **THEN** its rule and inset distinguish it without a large card and alert callouts retain their type styling

### Requirement: Continuous inline code decoration
Visual Edit, Read and the rendered pane of Split Preview SHALL display one inline code span with continuous shading and normal code glyph spacing across unused line break opportunities. The outer padding and rounding SHALL belong to the span edges. Rendering SHALL retain soft wrapping for long code and the original text mapping.

#### Scenario: A long identifier fits on one line
- **WHEN** a single long inline identifier with hyphens fits on one rendered line
- **THEN** the hyphens introduce no interior rounded edges, padding or visible background seams
- **AND** independently authored snippets separated by prose retain their own edges

#### Scenario: A command wraps in a narrow pane
- **WHEN** a long inline command wraps across lines
- **THEN** the wrapped fragments retain code styling and the text can be selected across the break without extra characters
