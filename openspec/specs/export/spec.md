# export

## Purpose

Covers the multi-format export engine and YAML front matter metadata handling. The exports range from full-fidelity (HTML, DOCX, LaTeX) to deliberately limited (a simple single-page text PDF and basic text-snapshot PNG/JPEG). Rich image export fidelity is **not** part of this capability — it is a future candidate.

## Requirements

### Requirement: Multi-format document export
The export engine SHALL export the document to Markdown, styled HTML, plain HTML, LaTeX, DOCX, PDF, and basic PNG/JPEG text snapshots, prompting the user for an output path and suggesting a filename based on the current document. For PDF and DOCX, the producing implementation SHALL be selected by the `[export] backend` preference: `builtin` (the default) SHALL write the file directly through the built-in PDF writer / built-in DOCX writer without spawning any pandoc subprocess, while `pandoc` SHALL first attempt the absorbed Typune export engine (pandoc subprocess, with the PDF engine taken from the `[export] pdf_engine` config value, default `xelatex`) and silently fall back to the built-in implementation when the external tool is unavailable or the conversion fails, so export always succeeds without external dependencies. The status bar message for a successful PDF/DOCX export SHALL disclose which backend produced the file. When the backend preference is `builtin`, the built-in-writer message SHALL be neutral and SHALL NOT hint that installing pandoc yields richer output. When the `pandoc` preference falls back to the built-in writer, the status message SHALL retain the hint that installing pandoc yields richer DOCX output (PDF stays neutral because the built-in PDF writer is the rich default) and SHALL additionally indicate the failure category (pandoc not found vs. conversion error). Export failures SHALL be reported with user-facing status messages.

#### Scenario: Engine-produced export is disclosed
- **WHEN** the backend preference is `pandoc` and the user exports to PDF or DOCX with the pandoc engine succeeding
- **THEN** the status message names the output path and indicates the pandoc engine produced it

#### Scenario: Built-in preference exports without pandoc
- **WHEN** the backend preference is `builtin` (or unset) and the user exports to PDF or DOCX
- **THEN** the file is produced by the built-in writer, no pandoc subprocess is spawned, and the status message names the output path and indicates the built-in writer neutrally without hinting that installing pandoc improves output

#### Scenario: Built-in fallback is disclosed with a hint
- **WHEN** the backend preference is `pandoc` and the DOCX export falls back to the built-in writer
- **THEN** the status message names the output path, indicates the built-in writer was used, and hints that installing pandoc improves output quality

#### Scenario: Built-in PDF export is disclosed neutrally
- **WHEN** PDF is exported through the built-in writer, whether by preference or by fallback
- **THEN** the status message names the output path and indicates the built-in PDF engine produced it, without hinting that installing pandoc improves output quality

#### Scenario: Engine failure category is disclosed
- **WHEN** the backend preference is `pandoc` and the pandoc engine fails (binary missing or conversion error) so the fallback produces the file
- **THEN** the status message indicates which failure category occurred

#### Scenario: PDF engine is configurable via the config file
- **WHEN** `[export] pdf_engine` is set in `config.toml` (e.g. `"pdfroff"`, `"tectonic"`)
- **THEN** the pandoc invocation for PDF export uses that engine instead of the default `xelatex`

#### Scenario: Full-fidelity text exports
- **WHEN** the user exports to styled HTML, plain HTML, LaTeX, or DOCX
- **THEN** the export preserves headings, lists, tables (with parsed alignment for LaTeX/HTML), code blocks, math fallback, and footnote/highlight/superscript constructs as each format allows

#### Scenario: PDF and DOCX fallback without pandoc
- **WHEN** the backend preference is `pandoc` and the engine path fails (tool missing or conversion error)
- **THEN** the editor silently falls back to the built-in implementation and the export still succeeds

#### Scenario: Basic image snapshot export
- **WHEN** the user exports to PNG or JPEG
- **THEN** a basic text snapshot of the document is produced

#### Scenario: Output path is chosen by the user
- **WHEN** the user triggers an export
- **THEN** the editor prompts for a save location and suggests a filename derived from the current document

#### Scenario: Export failures are reported
- **WHEN** an export step fails
- **THEN** the editor shows a user-facing status message describing the failure

### Requirement: YAML front matter parsing and export metadata
The parser SHALL recognize a leading `---`-delimited YAML front matter block, parse key/value pairs, hide the block in the preview, and use recognized metadata (title, author, date) in the HTML export. The parser does not perform full YAML schema validation.

#### Scenario: Front matter is recognized and parsed
- **WHEN** the document begins with a `---`-delimited block
- **THEN** the parser extracts the key/value metadata and the preview hides the front matter block

#### Scenario: HTML export uses title, author, date
- **WHEN** the document is exported to HTML and the front matter contains title, author, or date
- **THEN** the HTML export incorporates that metadata into the rendered document

### Requirement: Native HTML/LaTeX export fidelity
The built-in HTML export SHALL keep inline and display math payloads byte-identical to the authored LaTeX (modulo HTML escaping) — extended inline syntax (superscript, subscript, emoji, autolink, highlight) SHALL NOT rewrite text inside math containers. The built-in LaTeX export SHALL preserve resolved inline styling (bold, italic, strikethrough, highlight, superscript, subscript, inline code, links), derive table column alignment from the Markdown separator row, render fenced code as `lstlisting` blocks (naming the language only when listings supports it), and preserve resolved list structure. Consecutive sibling items of the same kind SHALL share an `itemize` or `enumerate` environment; nested items SHALL appear in child environments under their parent item rather than being flattened into the parent environment. Each ordered environment SHALL start at its resolved first item index, including after prose or a different list kind. Task-list checkboxes SHALL retain their checked/unchecked symbols at every depth, and existing rich item styling SHALL be preserved.

#### Scenario: Inline math survives the superscript extension
- **WHEN** a paragraph contains `$a^2+b^2=c^2$` together with extended inline syntax such as `x^2^`
- **THEN** the exported HTML carries `data-latex="a^2+b^2=c^2"` unmodified while `x^2^` still renders as `<sup>2</sup>`

#### Scenario: LaTeX preserves inline styles
- **WHEN** a paragraph with bold, strikethrough, highlight, superscript, and link spans is exported to LaTeX
- **THEN** the output uses `\textbf`, `\sout`, `\hl`, `\textsuperscript`, and `\href` rather than flattening to plain text

#### Scenario: LaTeX table alignment follows the separator row
- **WHEN** a table declares `|:--|:-:|--:|`
- **THEN** the LaTeX `longtable` column spec is `{lcr}`

#### Scenario: Task list renders as one environment with checkboxes
- **WHEN** consecutive task-list sibling items are exported to LaTeX
- **THEN** they share a single `itemize` environment and render `$\boxtimes$`/`$\square$` markers

#### Scenario: Nested lists retain their parent and kind
- **WHEN** a list item contains child items, including a child list whose ordered or unordered kind differs from its parent
- **THEN** the child items are exported in a nested environment of the appropriate kind beneath that parent item
- **AND** later top-level siblings remain in the parent environment rather than joining the child environment

#### Scenario: Ordered environments retain their starting values
- **WHEN** ordered lists start at values other than 1 or are separated by prose or another list kind
- **THEN** each ordered environment begins at its resolved first item index and subsequent sibling items increment from that value
- **AND** no ordered environment silently restarts at 1

### Requirement: Built-in HTML export renders static diagrams
The built-in styled and plain HTML exporters SHALL resolve registered diagram fences through the same GUI-free diagram registry used by preview. A valid Mermaid fence SHALL be replaced with sanitized inline SVG inside a stable diagram container after Markdown extended-inline and math transformations have completed. The exported document SHALL NOT add Mermaid.js, executable scripts, external diagram resources, network dependencies, or interactive event handlers. Diagram rendering failures SHALL NOT fail the entire HTML export; the exporter SHALL instead preserve the exact authored source as escaped fenced-code fallback content. DOCX diagram embedding follows the Word export requirements.

#### Scenario: Styled HTML contains inline Mermaid SVG
- **WHEN** a document with a valid Mermaid fence is exported as styled HTML
- **THEN** the output contains sanitized inline SVG for that fence and contains no Mermaid runtime script or remote renderer reference

#### Scenario: Plain HTML contains inline Mermaid SVG without default CSS
- **WHEN** a document with a valid Mermaid fence is exported as plain HTML
- **THEN** the output contains the same static diagram semantics while continuing to omit Markion's default document stylesheet

#### Scenario: Invalid Mermaid source falls back without failing export
- **WHEN** the Mermaid backend rejects a diagram during styled or plain HTML export
- **THEN** export succeeds with escaped code fallback containing the exact authored diagram source

#### Scenario: Diagram SVG bypasses Markdown text rewriting
- **WHEN** generated SVG labels contain characters that resemble Markion extended inline syntax or math delimiters
- **THEN** the sanitized SVG is inserted after those Markdown transformations and its label content is not rewritten by them

#### Scenario: Other export formats keep current behavior
- **WHEN** a document with a Mermaid fence is exported to Markdown, LaTeX, PNG, or JPEG
- **THEN** that format follows its pre-existing code-block or text-snapshot behavior rather than claiming rich diagram rendering

### Requirement: Built-in HTML export renders static math
The built-in styled and plain HTML exporters SHALL render valid inline and display math through the same GPUI-free math renderer used by native preview. Each formula SHALL be emitted in a stable inline/display container containing its byte-identical authored payload (modulo HTML attribute escaping) in `data-latex`, style/validity metadata, an accessible authored-source label or fallback, and sanitized self-contained SVG. Exported math SHALL require no script, browser-side renderer, network resource, event handler, external font, or interactive runtime. A rendering failure SHALL NOT fail the document export and SHALL instead preserve exact escaped authored syntax in a stable error container. DOCX equations follow the Word export requirements.

#### Scenario: Styled HTML contains self-contained formula SVG
- **WHEN** a document with valid inline and display math is exported as styled HTML
- **THEN** each formula is represented by sanitized self-contained SVG with the correct inline or display semantics
- **AND** the document contains no client-side math runtime or remote renderer reference

#### Scenario: Plain HTML contains static math without default document CSS
- **WHEN** the same document is exported as plain HTML
- **THEN** it contains the same static formula semantics and source metadata
- **AND** it continues to omit Markion's default document stylesheet

#### Scenario: Authored LaTeX survives extended-inline processing
- **WHEN** a paragraph contains `$a^2+b^2=c^2$` together with extended inline syntax such as `x^2^`
- **THEN** the formula container carries `data-latex="a^2+b^2=c^2"` byte-identically after HTML escaping while `x^2^` renders as superscript
- **AND** generated SVG and formula payload are not rewritten by later Markdown text transformations

#### Scenario: Invalid math falls back without failing export
- **WHEN** the math renderer rejects an expression during styled or plain HTML export
- **THEN** export succeeds with a stable error container containing the exact escaped authored math syntax and validity metadata
- **AND** no stale SVG from another expression is emitted

#### Scenario: Formula SVG is inert and self-contained
- **WHEN** exported formula SVG is inspected
- **THEN** it contains no script, event handler, external link, external font, or network-loaded resource
- **AND** authored text and metadata cannot inject markup

#### Scenario: Other export formats keep current behavior
- **WHEN** a document with math is exported to Markdown, LaTeX, PNG, or JPEG
- **THEN** that format follows its pre-existing source-preserving, Unicode fallback, pandoc, or text-snapshot behavior rather than claiming the new static-SVG path

#### Scenario: PDF math follows the PDF writer requirements
- **WHEN** a document with math is exported to PDF
- **THEN** the built-in writer applies the math behavior defined by the built-in PDF writer requirements, and the pandoc engine path keeps its native LaTeX math behavior — neither claims the static-SVG path

### Requirement: Built-in DOCX fallback package completeness
The built-in DOCX writer SHALL emit a structurally complete OOXML package in which every style, numbering, and relationship reference resolves. The package SHALL include `word/styles.xml` (with `docDefaults` and paragraph/character styles for Normal, Title, Heading1 through Heading6, Quote, and code), `word/numbering.xml`, `word/theme/theme1.xml`, `word/settings.xml`, and `word/fontTable.xml`, in addition to the existing content-types, relationships, core-properties, and document parts. Headings at every Markdown level (H1–H6) SHALL map to their own distinct heading style.

#### Scenario: All style references resolve
- **WHEN** a document containing headings H1–H6 is exported via the built-in DOCX writer
- **THEN** the package contains `word/styles.xml` defining Heading1 through Heading6 and Normal
- **AND** every `w:pStyle` value used in `word/document.xml` is defined in `word/styles.xml`

#### Scenario: Six distinct heading levels
- **WHEN** a document contains headings from `#` through `######`
- **THEN** `word/document.xml` references six distinct styles Heading1–Heading6 with no collapse of deeper levels

#### Scenario: Front matter title uses a Title style
- **WHEN** a cover is requested and front matter supplies its title
- **THEN** the Title-styled paragraph appears on the cover only, outside the article and automatic contents

#### Scenario: Front matter title stays in metadata
- **WHEN** front matter provides a title and no cover is requested
- **THEN** the writer SHALL keep the title in `docProps/core.xml` and SHALL exclude front matter from the article and automatic contents
- **AND** headings authored in the article remain eligible for the contents

### Requirement: Built-in DOCX fallback inline fidelity
The built-in DOCX writer SHALL preserve resolved inline styling by consuming the rich-text spans already computed for preview. Bold, italic, strikethrough, highlight, superscript, subscript, and inline code SHALL map to the corresponding `w:rPr` properties (with `w:highlight` for highlight and `w:vertAlign` for super/subscript), and links SHALL be emitted as real `w:hyperlink` elements backed by external relationships in `word/_rels/document.xml.rels` so the target URL survives. Inline code SHALL use a monospace font declaration.

#### Scenario: Inline styles are preserved
- **WHEN** a paragraph contains bold, italic, strikethrough, highlight, superscript, subscript, and inline code spans
- **THEN** `word/document.xml` carries `w:b`, `w:i`, `w:strike`, `w:highlight`, `w:vertAlign` (superscript/subscript), and a monospace `w:rFonts` run respectively, rather than flattening to plain text

#### Scenario: Links keep their targets
- **WHEN** a paragraph contains `[label](https://example.com)`
- **THEN** the document contains a `w:hyperlink` for `label` whose relationship in `word/_rels/document.xml.rels` targets `https://example.com`

#### Scenario: Nested inline styles compose
- **WHEN** a span carries multiple styles (e.g. bold italic)
- **THEN** the run carries all corresponding `w:rPr` properties simultaneously

### Requirement: Built-in DOCX fallback structural lists
The built-in DOCX writer SHALL render unordered, ordered, and task lists as real Word list paragraphs. `word/numbering.xml` SHALL define abstract bullet and decimal numbering formats; list items SHALL reference them via `w:numPr` with `w:ilvl` reflecting the item's nesting depth, so nested lists keep their hierarchy and remain editable in Word. Task-list items SHALL keep a checked/unchecked marker prefix until Word checkbox content controls are adopted.

#### Scenario: Nested lists keep depth
- **WHEN** a document contains a bullet list nested two levels deep
- **THEN** items at each depth reference the numbering definition with the matching `w:ilvl` and render with increasing indentation in Word

#### Scenario: Ordered lists are auto-numbered
- **WHEN** a document contains an ordered list
- **THEN** items use a decimal `w:numFmt` and no literal `1. ` text is emitted for the marker

### Requirement: Built-in DOCX fallback typography and page setup
The built-in DOCX writer SHALL declare east-asian fonts for CJK text. `docDefaults` and the heading styles SHALL carry `w:rFonts` with an `w:eastAsia` attribute (body, heading, and code styles each with a sensible default), so Chinese text renders with a controlled font instead of Word fallback heuristics. The default page setup SHALL be A4 with 2.54 cm margins instead of hard-coded US Letter.

#### Scenario: CJK fonts are declared
- **WHEN** any document is exported via the built-in DOCX writer
- **THEN** `word/styles.xml` `docDefaults` and heading styles carry `w:rFonts` `w:eastAsia` declarations

#### Scenario: Default page is A4
- **WHEN** a document is exported with default options
- **THEN** `w:sectPr` in `word/document.xml` specifies A4 dimensions (11906×16838 twips) and 1440-twip margins

### Requirement: Built-in DOCX fallback embeds local images
The built-in DOCX writer SHALL embed image bytes into the package from three resolvable sources: a local file (relative paths resolved against the document's directory), a remote `http(s)` image whose bytes were prefetched by the export flow, and a `data:` URI decoded inline. Every resolved payload SHALL be normalized before embedding: PNG and JPEG bytes pass through with sniffed dimensions, other decodable raster payloads (GIF, WebP, …) are decoded and re-encoded as PNG, and SVG payloads are rasterized to PNG with system fonts loaded (supersampled for crispness, reported at the SVG's natural size). An embedded image SHALL be copied into `word/media/` with a unique name, declared in `[Content_Types].xml`, and referenced from `word/document.xml` as a `w:drawing` sized in EMUs so that images wider than the text column are scaled down to fit while narrower images keep their natural pixel size (at 96 DPI). The image's alt text SHALL be preserved as the drawing's description. The export flow SHALL prefetch remote images concurrently off the main thread with bounded per-image timeouts and size caps before invoking the writer; images whose fetch fails (offline, HTTP error, oversized) or whose payload cannot be normalized SHALL keep the existing `alt: url` text fallback, and the export SHALL still succeed. The `text-fallback` image policy SHALL continue to export every image (local and remote) as text on both backends.

#### Scenario: Local image is embedded
- **WHEN** a document references `![diagram](images/diagram.png)` and the file exists relative to the document
- **THEN** the package contains `word/media/` with the image bytes, a relationship, a content-type entry for the extension, and a `w:drawing` in the document flow

#### Scenario: Oversized image is scaled to the column
- **WHEN** an embedded image's natural width at 96 DPI exceeds the text column width
- **THEN** the `wp:extent` scales it down proportionally to fit the column

#### Scenario: Prefetched remote image is embedded
- **WHEN** a document references `![chart](https://example.com/chart.png)` and the export flow's prefetch delivered that URL's PNG bytes to the writer
- **THEN** the package contains `word/media/` with the fetched bytes and a `w:drawing` in the document flow, with the alt text as the description

#### Scenario: Data-URI image is embedded
- **WHEN** a document references a base64 PNG `data:` URI image
- **THEN** the writer decodes the payload inline and embeds it like a local image, without any network access

#### Scenario: Raster and vector payloads are normalized
- **WHEN** a resolved image payload is GIF, WebP, or SVG
- **THEN** the writer embeds it as a PNG `w:drawing` (rasterized from SVG at natural size) instead of the text fallback

#### Scenario: Missing or remote images keep the text fallback
- **WHEN** an image source is remote and its bytes were not prefetched (fetch failed, timed out, was oversized), or a data URI that does not decode, or a local path that does not exist, or a payload the writer cannot normalize
- **THEN** the writer emits the existing `alt: url` text paragraph and the export still succeeds

### Requirement: Built-in DOCX fallback table fidelity
The built-in DOCX writer SHALL render tables with a bold header row marked `w:tblHeader` (repeat as header on page breaks), per-column horizontal alignment (`w:jc`) derived from the parsed Markdown separator row, preserved inline styles within cells, and a table width fitted to the text column with proportional column widths. Raw HTML `<table>` blocks SHALL be parsed into the same table structure rather than flattening each cell into a scattered paragraph.

#### Scenario: Header row repeats and is bold
- **WHEN** a table is exported via the built-in writer
- **THEN** the first `w:tr` carries `w:tblHeader` and its runs carry `w:b`

#### Scenario: Column alignment follows the separator row
- **WHEN** a table declares `|:--|:-:|--:|`
- **THEN** the columns render left/center/right aligned via `w:jc` in their cells

#### Scenario: HTML table keeps its structure
- **WHEN** the document contains a raw `<table>` block
- **THEN** the export contains a real `w:tbl` with the parsed rows and cells instead of one paragraph per cell

### Requirement: Built-in DOCX fallback renders math as OMML
The built-in DOCX writer SHALL convert supported inline and display math into editable OMML (`m:oMath` / `m:oMathPara`), including nested fractions, radicals, scripts, sums, integrals, limits, accents, styled symbols, matrices, cases and aligned equations. Conversion SHALL preserve the mathematical structure even when image embedding is disabled. Only when conversion cannot preserve the notation and embedding is enabled SHALL the writer embed a rendered formula with its LaTeX description if the native renderer accepts it. Otherwise the math zone SHALL contain the authored LaTeX source without a prefix. Each failure SHALL be local.

#### Scenario: Display math becomes a native equation
- **WHEN** a document contains a supported `$$`-fenced formula
- **THEN** `word/document.xml` contains an `m:oMathPara` representing the formula

#### Scenario: Structured math remains editable
- **WHEN** the document contains an inline matrix, a piecewise definition and a multiline derivation with nested fractions and limits
- **THEN** each expression uses editable equation structures without a raster copy, including under the text-only image policy

#### Scenario: Formulas beyond the editable subset
- **WHEN** an inline or display formula outside the editable subset can be rendered and embedding is enabled
- **THEN** the equation appears inline or centered as appropriate with its source available as alternative text

#### Scenario: Unconvertible math preserves its source
- **WHEN** neither conversion nor image embedding can provide the formula
- **THEN** the math zone text is the byte-identical authored LaTeX and the export succeeds

### Requirement: Built-in DOCX fallback footnotes, rules, and alerts
The built-in DOCX writer SHALL emit real footnotes: `word/footnotes.xml` carries the definitions and the body carries `w:footnoteReference` marks, so references and definitions stay linked in Word. Horizontal rules SHALL render as a paragraph with a bottom border rather than literal `----------` text. GFM alert blockquotes SHALL render as styled callout paragraphs (accented left border with a bold kind label) rather than `> `-prefixed text.

#### Scenario: Footnote reference links to its definition
- **WHEN** a document contains `[^a]` and its definition
- **THEN** the body carries a `w:footnoteReference w:id` and `word/footnotes.xml` contains the matching `w:footnote`

#### Scenario: Horizontal rule is a border
- **WHEN** the document contains `---` as a thematic break
- **THEN** the export contains a paragraph with `w:pBdr` bottom border and no literal dash text

#### Scenario: GFM alert renders as a callout
- **WHEN** the document contains `> [!WARNING]` with a body
- **THEN** the export renders a bold kind label and the body with callout-style borders/indentation

#### Scenario: Footnote definitions appear in reverse order
- **WHEN** the article references A before B but defines B before A
- **THEN** the writer SHALL number the references and serialize the corresponding definitions in first-use order, preserving the text of each note
- **AND** repeated references retain their assigned ID and ordinary superscripts remain ordinary text

### Requirement: DOCX package is deflate-compressed
The built-in DOCX writer SHALL compress package entries with deflate instead of storing them uncompressed.

#### Scenario: Package entries are compressed
- **WHEN** any document is exported via the built-in writer
- **THEN** the ZIP local file headers use compression method 8 (deflate) and the package opens correctly in Word

### Requirement: Pandoc engine styling and resources
The DOCX pandoc engine path SHALL style its output through a reference document: a bundled default reference docx with CJK-friendly typography is used unless `[export] reference_doc` in `config.toml` points to a user-supplied file. The engine invocation SHALL pass `--resource-path` set to the current document's directory so relative image paths resolve, SHALL enable the pandoc Markdown extensions corresponding to Markion's extended inline syntax (at minimum `mark`, `superscript`, `subscript`), and SHALL apply a code `--highlight-style`. A table of contents (`--toc`) SHALL be emitted when the export options request it (default off).

#### Scenario: Bundled reference doc styles the output
- **WHEN** pandoc is available and no `reference_doc` is configured
- **THEN** the DOCX pandoc invocation includes `--reference-doc` pointing at the bundled template

#### Scenario: User reference doc overrides the bundled one
- **WHEN** `[export] reference_doc` names an existing file
- **THEN** the invocation uses that file instead of the bundled template

#### Scenario: Relative images resolve on the engine path
- **WHEN** the document references a relative image path and the pandoc engine runs
- **THEN** the invocation includes `--resource-path` containing the document's directory

#### Scenario: Extended inline syntax is enabled for pandoc
- **WHEN** the document contains `==highlight==`, `^superscript^`, or `~subscript~`
- **THEN** the pandoc invocation enables the `mark`, `superscript`, and `subscript` extensions so the engine output preserves them

### Requirement: Configurable pandoc binary path
The pandoc binary location SHALL be configurable via `[export] pandoc_path` in `config.toml` and through the Preferences panel Export tab (a file picker plus a reset action). When unset, the engine locates `pandoc` on the system PATH as today.

#### Scenario: Configured pandoc path is used
- **WHEN** `[export] pandoc_path` names an executable
- **THEN** the DOCX/PDF engine invocations use that executable instead of a PATH lookup

#### Scenario: Pandoc path is editable in the Preferences panel
- **WHEN** the user picks a pandoc binary through the Export tab's file picker
- **THEN** subsequent engine invocations use that path, the choice persists, and resetting returns to the PATH lookup

### Requirement: User-facing DOCX export options
DOCX export options SHALL be configured in the Preferences panel rather than at export time: page size (A4, Letter, Legal), table of contents on either backend (default off in Standard), and image embedding policy (embed local images vs. text fallback, default embed). Triggering a DOCX export SHALL show the delivery review before the save-path prompt and apply the stored options. Both the pandoc engine path and the built-in writer SHALL honor the applicable options. The options SHALL persist across sessions via the `[export.docx]` config section.

#### Scenario: Options reach the engine path
- **WHEN** the backend preference is `pandoc`, pandoc is available, and the table of contents option is enabled
- **THEN** the pandoc invocation includes `--toc`

#### Scenario: Options reach the built-in writer
- **WHEN** the backend preference is `builtin` with Letter page size selected
- **THEN** the built-in writer's `w:sectPr` uses Letter dimensions instead of the A4 default

#### Scenario: Options reach the fallback path
- **WHEN** the backend preference is `pandoc`, the engine fails, and Letter page size is selected
- **THEN** the built-in fallback writer's `w:sectPr` uses Letter dimensions instead of the A4 default

#### Scenario: Image policy is honored
- **WHEN** the user selects the text-fallback image policy
- **THEN** local images export as `alt: url` text on both backends instead of being embedded

#### Scenario: Options persist across sessions
- **WHEN** the user changes a DOCX export option and later restarts the app
- **THEN** the Preferences panel presents the previously used options and the next export applies them

#### Scenario: Export goes straight to the save prompt
- **WHEN** the user confirms the DOCX delivery review
- **THEN** the save-path prompt opens without requesting new export settings

### Requirement: Built-in PDF writer pagination and document structure
The built-in PDF writer SHALL produce a true multi-page document: content is laid out with UAX#14 line breaking (CJK text may break between characters, Latin text at word boundaries), flows across as many pages as needed with no truncation, and respects the configured page size and margins. Headings SHALL generate PDF outline bookmarks matching their hierarchy, and the document metadata (title, author, date from YAML front matter, with the file-stem title fallback) SHALL be written to the PDF document properties. An optional page-number footer SHALL be emitted when enabled (default on).

#### Scenario: Long document paginates without loss
- **WHEN** a document whose rendered length exceeds one page is exported via the built-in writer
- **THEN** the PDF contains all content across multiple pages with no text truncated

#### Scenario: CJK paragraph wraps correctly
- **WHEN** a paragraph of Chinese text without spaces exceeds the line width
- **THEN** the text breaks between characters at the margin instead of overflowing the page

#### Scenario: Headings become outline bookmarks
- **WHEN** a document with `#`, `##`, and `###` headings is exported
- **THEN** the PDF outline contains matching nested bookmarks

#### Scenario: Front matter metadata is embedded
- **WHEN** the document front matter provides title, author, and date
- **THEN** the PDF document properties carry those values

### Requirement: Built-in PDF writer fonts and CJK support
The built-in PDF writer SHALL embed subsetted fonts covering every rendered glyph; it SHALL NOT substitute placeholder characters (such as `?`) for any Unicode content, and it SHALL NOT draw Latin letters using a Symbol/Pi encoding (Adobe Symbol-style Greek lookalikes). Font resolution SHALL use ordered fallback stacks — a configured or per-OS system CJK font (Microsoft YaHei, PingFang SC, Noto Sans CJK SC) before a bundled OFL-licensed Noto Sans SC subset as the guaranteed fallback — declared separately for body, heading, and code text. The body stack's Latin face SHALL be the bundled Libertinus Serif family, even when the host fontconfig `serif` alias names a different face. Document language SHALL be detected well enough to select CJK-aware line breaking and CJK–Latin spacing when the document is predominantly Chinese.

#### Scenario: Chinese text renders without substitution
- **WHEN** a document containing Chinese text is exported via the built-in writer
- **THEN** the PDF embeds a font covering those glyphs and no character is replaced by a placeholder

#### Scenario: Export works without any system CJK font
- **WHEN** the built-in writer exports Chinese text on a system with no CJK system font
- **THEN** the bundled fallback font still renders the common Han glyphs

#### Scenario: Code blocks use a monospace stack
- **WHEN** a document contains a fenced code block
- **THEN** the code text renders with the monospace fallback stack, distinct from the body stack

#### Scenario: Latin body text keeps Latin letters
- **WHEN** a paragraph of regular or italic English is exported via the built-in writer on a host whose fontconfig `serif` alias is a Symbol or Pi family
- **THEN** the PDF draws and encodes those letters as Latin (for example `This` stays `This`), not as Greek homoglyphs from a Symbol encoding

### Requirement: Built-in PDF writer block fidelity
The built-in PDF writer SHALL render the cached preview blocks with structural fidelity: distinct heading levels H1–H6; bulleted, ordered (auto-numbered, no literal marker text), and task lists with nesting preserved; blockquotes as indented, visually set-off blocks; GFM alerts as styled callouts with a bold kind label; fenced code blocks in monospace with syntax highlighting and no mid-block page break when avoidable; tables with a bold header row repeated across page breaks and per-column alignment from the separator row, including parsed raw-HTML tables; horizontal rules as graphical rules; footnotes as real page footnotes linked from their references. The writer SHALL render supported Mermaid fences as static vector diagrams in document order, including inside quotes and alerts. It SHALL match the first fence info token `mermaid` case-insensitively, use the same offline rendering and safety limits as preview, retain text labels and scale diagrams proportionally to fit the printable width and height. If rendering fails, the writer SHALL preserve the diagram source as code and continue exporting. Other fences SHALL retain their existing code formatting.

#### Scenario: Ordered list is auto-numbered
- **WHEN** a document contains an ordered list
- **THEN** the PDF shows generated numbers with no literal `1.` marker text

#### Scenario: Table header repeats across pages
- **WHEN** a table spans a page break
- **THEN** the header row renders again at the top of the continued table

#### Scenario: GFM alert renders as a callout
- **WHEN** the document contains `> [!WARNING]` with a body
- **THEN** the PDF renders a bold WARNING label and a styled callout block rather than `> `-prefixed text

#### Scenario: Footnote reference resolves on the page
- **WHEN** a document contains `[^a]` and its definition
- **THEN** the reference links to a footnote rendered at the bottom of the page

#### Scenario: Mermaid and source examples in one PDF
- **WHEN** the built-in writer exports a `MerMaid title` fence with Chinese and Latin labels, followed by `mmd`, `mermaid-source` and Rust fences
- **THEN** the PDF shows the first diagram and its labels in place of its source, followed by three code blocks in order
- **AND** export leaves the Markdown and cached preview unchanged

#### Scenario: Large diagram in a quote
- **WHEN** a quoted Mermaid diagram is wider or taller than the available print area
- **THEN** the whole drawing fits on one page within the quote column and page margins at its original aspect ratio

#### Scenario: Failed diagram alongside a valid diagram
- **WHEN** one Mermaid fence is invalid or exceeds the rendering limits and another is valid
- **THEN** the failed fence remains readable as code and the valid diagram still renders

### Requirement: Built-in PDF writer inline fidelity
The built-in PDF writer SHALL preserve resolved inline styling from the rich-text spans: bold, italic, strikethrough, highlight, superscript, subscript, and inline code map to the corresponding PDF text styling (weight, style, background, baseline offset, monospace stack), nested styles compose, and links render as clickable PDF links whose targets survive. Inline code SHALL use the monospace stack.

#### Scenario: Inline styles are preserved
- **WHEN** a paragraph contains bold, italic, strikethrough, highlight, superscript, subscript, and inline code spans
- **THEN** the PDF renders each with its distinct styling rather than flattening to plain text

#### Scenario: Links keep their targets
- **WHEN** a paragraph contains `[label](https://example.com)`
- **THEN** the PDF contains a clickable link on `label` targeting `https://example.com`

### Requirement: Built-in PDF writer embeds local images
The built-in PDF writer SHALL embed images whose bytes resolve — local files (paths resolved against the document's directory, accepted by payload content rather than extension), remote `http(s)` images prefetched by the export flow, and decoded `data:` URIs. Every resolved payload SHALL be normalized: PNG and JPEG bytes pass through with sniffed dimensions, SVG passes through as the native vector image variant, and other decodable raster payloads (GIF, WebP, …) are decoded and re-encoded as PNG. Images wider than the text column SHALL be scaled down to fit while narrower images keep their natural size at 96 DPI, and the alt text SHALL be preserved as the image's accessibility description. Unresolvable or undecodable image sources SHALL fall back to an `alt: url` text paragraph without failing the export.

#### Scenario: Local image is embedded and scaled
- **WHEN** a document references `![diagram](images/diagram.png)` wider than the text column and the file exists relative to the document
- **THEN** the PDF embeds the image scaled to the column width

#### Scenario: Prefetched remote image is embedded
- **WHEN** a document references `![chart](https://example.com/chart.png)` and the export flow's prefetch delivered that URL's bytes
- **THEN** the PDF embeds the image with the alt text as its accessibility description

#### Scenario: Remote SVG stays vector
- **WHEN** a prefetched remote image is an SVG payload
- **THEN** the PDF embeds it through the native vector image variant rather than dropping it to text

#### Scenario: Raster families are normalized
- **WHEN** a resolved image payload is GIF or WebP
- **THEN** the writer decodes it and embeds a PNG re-encoding instead of the text fallback

#### Scenario: Data-URI image is embedded
- **WHEN** a document references a base64 image `data:` URI
- **THEN** the writer decodes the payload inline and embeds it like a local image, without any network access

#### Scenario: Missing or remote images keep the text fallback
- **WHEN** an image source is remote and its bytes were not prefetched (fetch failed, timed out, was oversized), or a data URI that does not decode, or a local path that does not exist, or a payload the writer cannot decode
- **THEN** the writer emits the `alt: url` text and the export still succeeds

### Requirement: Built-in PDF writer renders math
The built-in PDF writer SHALL render valid inline and display math as vector graphics through the same GPUI-free math renderer used by native preview and HTML export, embedded as SVG, so exported formulas match the preview. Inline math SHALL participate in prose layout as a single measured atom aligned to the surrounding text baseline and SHALL NOT split across a line break. When the math renderer rejects a formula, the writer SHALL emit the byte-identical authored LaTeX source in code styling — a code-styled block for display math, a code-styled in-flow run for inline math — and the export SHALL still succeed.

#### Scenario: Display math matches the preview
- **WHEN** a document contains a valid `$$`-fenced formula
- **THEN** the PDF embeds the same sanitized SVG the preview renders, as a display equation

#### Scenario: Inline math matches the preview
- **WHEN** a paragraph contains a valid `$…$` formula mixed with surrounding prose
- **THEN** the PDF embeds the same sanitized SVG the preview renders, as a baseline-aligned inline atom rather than the authored `$…$` source as code-styled text

#### Scenario: Unrenderable math preserves its source
- **WHEN** the math renderer rejects a formula
- **THEN** the PDF contains the byte-identical authored LaTeX in code styling and the export succeeds

### Requirement: User-facing PDF export options
PDF export options SHALL be configured in the Preferences panel and persisted in the `[export.pdf]` config section: page size (A4, Letter, Legal; default A4), page margin in millimetres (default 25), table of contents (default off), and page-number footer (default on). The built-in writer SHALL apply all four options; the pandoc engine path SHALL map page size to `--variable=geometry:` and the table of contents to `--toc`. Unknown or missing values SHALL fall back to the defaults.

#### Scenario: Options reach the built-in writer
- **WHEN** Letter page size and a 20 mm margin are configured
- **THEN** the built-in PDF uses Letter geometry with 20 mm margins

#### Scenario: Table of contents is emitted
- **WHEN** the table-of-contents option is enabled and the document contains headings
- **THEN** the PDF opens with an outline page listing the headings with page numbers

#### Scenario: Options reach the pandoc engine path
- **WHEN** the pandoc engine runs with Legal page size and the table of contents enabled
- **THEN** the invocation includes the Legal geometry variable and `--toc`

### Requirement: Pandoc PDF engine fonts and resources
The pandoc PDF engine path SHALL configure CJK-capable fonts: when the document contains CJK text, the invocation SHALL pass a `CJKmainfont` variable naming an available per-OS system font (Microsoft YaHei on Windows, PingFang SC on macOS, Noto Sans CJK SC on Linux), overridable via config. The invocation SHALL pass `--resource-path` set to the current document's directory so relative image paths resolve, SHALL NOT pass flags that only affect HTML output (such as `--katex`), and SHALL honor the configured PDF page size via the geometry variable.

#### Scenario: CJK document gets a CJK font
- **WHEN** a document containing Chinese text is exported via the pandoc engine
- **THEN** the invocation includes a `CJKmainfont` variable naming a platform-appropriate font

#### Scenario: Relative images resolve on the engine path
- **WHEN** the document references a relative image path and the pandoc engine runs
- **THEN** the invocation includes `--resource-path` containing the document's directory

#### Scenario: No HTML-only flags are passed
- **WHEN** any PDF pandoc invocation is built
- **THEN** it does not contain `--katex`

### Requirement: Format-aware export destination dialogs
Each styled HTML, plain HTML, PDF, LaTeX, DOCX, PNG, and JPEG export action SHALL open a save dialog that identifies the selected output type and advertises that type's accepted filename extensions. The selected action SHALL remain authoritative for the exporter: filename text SHALL NOT select a different encoder. Before exporting, the editor SHALL preserve an accepted extension case-insensitively and SHALL replace a missing, empty, or incompatible final extension with the selected type's canonical extension.

The extension profiles SHALL be: styled HTML accepts `.html` and `.htm` with canonical `.html`; plain HTML accepts `.html` and `.htm` with canonical `.html` and keeps the `.plain.html` suggested suffix; PDF accepts/canonicalizes to `.pdf`; LaTeX accepts `.tex` and `.latex` with canonical `.tex`; DOCX accepts/canonicalizes to `.docx`; PNG accepts/canonicalizes to `.png`; and JPEG accepts `.jpg` and `.jpeg` with canonical `.jpg`.

#### Scenario: Export dialog identifies the selected type
- **WHEN** the user invokes a format-specific export action
- **THEN** the save dialog's title, file-type label, accepted extensions, and suggested filename correspond to that action's output profile

#### Scenario: Missing or incompatible export extension is normalized
- **WHEN** the user confirms an export path whose final extension is missing, empty, or not accepted by the selected output profile
- **THEN** the editor replaces the final extension with that profile's canonical extension before invoking the exporter

#### Scenario: Accepted export extension alias is preserved
- **WHEN** the user confirms a path using an accepted alias such as `.htm`, `.latex`, or `.jpeg` in any letter case
- **THEN** the editor preserves that path and exports the selected format to it

#### Scenario: Filename does not switch the exporter
- **WHEN** the user invokes PDF export but types a filename ending in an extension associated with another format
- **THEN** the editor normalizes the path to `.pdf` and invokes the PDF exporter rather than switching formats

#### Scenario: Plain HTML keeps its distinguishing suggestion
- **WHEN** the user invokes plain HTML export for a document whose stem is `report`
- **THEN** the dialog suggests `report.plain.html` while advertising the HTML extensions

#### Scenario: Export cancellation is non-destructive
- **WHEN** the user cancels a format-aware export dialog
- **THEN** no file is written and the document path, contents, dirty state, and undo history remain unchanged

### Requirement: Generated YAML front matter is structurally valid and lossless
Whenever Markion renders parsed metadata back to Markdown or constructs transient Markdown for a pandoc export, it SHALL serialize the complete front-matter mapping with one YAML-aware implementation. Recognized scalar fields, tags, and custom scalar, sequence, mapping, null, boolean, and numeric values MUST produce structurally valid YAML that parses back to the same `YamlFrontMatter` values. The implementation MUST NOT assemble YAML container values or title overrides by concatenating independently escaped line fragments.

#### Scenario: Single-element custom containers round trip
- **WHEN** custom metadata contains a one-element sequence or a one-entry mapping
- **THEN** rendered front matter parses successfully as one value beneath the original custom key
- **AND** the reparsed value equals the original sequence or mapping

#### Scenario: Nested and multiline metadata round trips
- **WHEN** metadata contains nested containers, multiline strings, Unicode line separators, YAML-looking scalars, quotes, backslashes, control characters, or text equal to `---` on its own line
- **THEN** the rendered front-matter block remains structurally valid
- **AND** parsing it returns values equal to the original metadata

#### Scenario: DOCX and PDF title overrides use canonical YAML serialization
- **WHEN** a pandoc DOCX or PDF export applies a title override containing newlines, carriage returns, quotes, backslashes, control characters, or a standalone `---` line
- **THEN** the transient Markdown input contains valid front matter whose parsed title equals the complete override
- **AND** the export input does not create an unintended YAML document boundary

#### Scenario: Export override does not rewrite the editor source
- **WHEN** a title override is applied while building transient pandoc input
- **THEN** only the typed metadata used for that export invocation changes
- **AND** the open document's canonical Markdown source, version, dirty state, and undo history remain unchanged

### Requirement: Built-in exports render definition lists
Built-in HTML export SHALL emit definition lists as `<dl>`, `<dt>`, and `<dd>` elements. The built-in DOCX, PDF, and LaTeX exporters SHALL render each definition-list term as a bold paragraph and each definition as a following paragraph; DOCX and LaTeX SHALL indent the definition. Inline formatting inside terms and definitions SHALL be preserved as it is for paragraphs.

#### Scenario: HTML export uses definition list elements
- **WHEN** a document containing `Term` followed by `: Definition` is exported to HTML with the built-in exporter
- **THEN** the output contains a `<dl>` with a `<dt>` for the term and a `<dd>` for the definition

#### Scenario: DOCX, PDF, and LaTeX export bold terms
- **WHEN** the same document is exported to DOCX, PDF, or LaTeX with the built-in exporters
- **THEN** the term appears as bold text and the definition text appears in a following paragraph, indented in DOCX and LaTeX

### Requirement: Exports SHALL show alert titles
Built-in exports SHALL label every GFM alert with its title: the custom title when the alert has one, otherwise the kind label (Note, Tip, Important, Warning, Caution). DOCX and PDF SHALL put the title in the existing bold alert label line. LaTeX SHALL emit the title as a bold first line inside the alert's quote environment. HTML SHALL render every alert as a blockquote carrying the `markdown-alert` and `markdown-alert-<kind>` classes whose first child is a `<p class="markdown-alert-title">` with the escaped title. The marker line of a titled alert SHALL NOT appear in any export's alert body.

#### Scenario: Titled alert in DOCX and PDF
- **WHEN** a document containing `> [!NOTE] 注意` followed by a quoted body line is exported to DOCX or PDF with the built-in exporters
- **THEN** the alert's bold label reads "注意" and the body does not contain `[!NOTE]`

#### Scenario: Titled alert in HTML
- **WHEN** the same document is exported to HTML
- **THEN** the output contains a blockquote with the `markdown-alert-note` class whose first child is `<p class="markdown-alert-title">注意</p>`
- **AND** the body does not contain `[!NOTE]`

#### Scenario: Untitled alert label in HTML and LaTeX
- **WHEN** a document containing `> [!TIP]` followed by a body line is exported to HTML or LaTeX
- **THEN** the alert shows the default label "Tip" as its title

### Requirement: Explicit link destinations SHALL take precedence over labels
Preview and built-in exports SHALL preserve the destination of an authored link even when its visible label resembles an automatically detected URL.

#### Scenario: An explicit link has a URL-shaped label
- **WHEN** the link label is a URL different from its authored destination
- **THEN** the label remains visible and the link leads to the authored destination
- **AND** generated HTML contains a single anchor for the link

### Requirement: PDF font fallback excludes rejected faces
When the built-in PDF writer selects a font face it cannot load for embedding, it SHALL resolve the text using compatible fallback faces before emitting glyphs.

#### Scenario: Incompatible host font has a compatible fallback
- **WHEN** shaping selects a host face the PDF writer rejects and another face can render the text
- **THEN** the PDF is exported with glyphs shaped and embedded from the compatible fallback

### Requirement: DOCX embeds rendered Mermaid diagrams

Desktop DOCX export SHALL place supported Mermaid fences in document order as self-contained, proportionally sized diagrams when embedding is enabled. The built-in writer SHALL provide native editable Word shapes, text and lines for representable flowcharts, sequence diagrams, class diagrams, state diagrams and ER diagrams. It SHALL preserve graph endpoint connections where supported by Word and retain the meaning of edge labels and relationship markers.

The built-in writer SHALL include sanitized SVG and PNG representations for compatibility. Readers SHALL be offered one drawing at each location. Diagrams outside the native mapping SHALL use the vector picture with bitmap fallback. A renderer failure or the text-only image policy SHALL retain readable diagram source. Other code fences SHALL keep their code formatting.

#### Scenario: Diagram in a document with code
- **WHEN** Markdown contains a valid Mermaid flowchart and a Rust fence
- **THEN** Word shows the diagram and Rust code in order

#### Scenario: Edit a diagram in Word
- **WHEN** an author opens a built-in export containing examples of all five supported diagram families in desktop Word
- **THEN** they can move shapes, edit text and adjust connectors, save the document and reopen their edits
- **AND** Markion leaves the source and versioned preview caches unchanged

#### Scenario: Compatible diagram display
- **WHEN** a reader cannot display the native canvas or a diagram has no native mapping
- **THEN** the document supplies a local SVG with a PNG backup at the same size, without duplicating the figure or its caption

#### Scenario: Unavailable diagram
- **WHEN** one Mermaid diagram is invalid or image embedding is disabled
- **THEN** Word contains its source and the rest of the export succeeds

### Requirement: Built-in DOCX paragraph breaks, cell spacing and Windows text fonts

The built-in DOCX writer SHALL leave positive margins inside all four cell edges in Markdown and raw HTML tables, with equal left and right insets inside the existing table width. On Windows it SHALL use Microsoft YaHei for normal prose and table text, including Chinese and Latin characters. Code and editable equations SHALL retain their dedicated typography.

The writer SHALL preserve authored line breaks from the rich text preview as line breaks in the Word paragraph.

#### Scenario: A quote has multiple lines of metadata
- **WHEN** the user exports a quoted paragraph with bold labels separated by authored line breaks
- **THEN** the lines remain distinct inside the same Word quote and retain their inline styles

#### Scenario: Text stays clear of the cell borders
- **WHEN** the writer exports a pipe table with aligned columns and an HTML table
- **THEN** both headers and data cells have equal left and right margins and balanced vertical spacing
- **AND** the pipe table retains the column alignments and fits the text column

#### Scenario: Mixed Chinese and English text on Windows
- **WHEN** the built-in writer exports Chinese prose, Latin text, a table, code and a supported formula on Windows
- **THEN** the body and table use Microsoft YaHei, code retains a monospace font and the equation remains editable

### Requirement: Built-in Word publication layouts

The built-in writer SHALL apply the selected Standard, Report or Compact layout and user overrides. A separate cover SHALL use editable text with optional local artwork from an image or the full-page picture in a DOCX cover. No template body, code, external resource or original title SHALL be imported. An invalid selected template SHALL produce a clear failure before writing the destination. Automatic contents SHALL have internal links and a Word TOC field. Optional page numbering SHALL start on the body and continue across orientation changes. The writer SHALL keep section breaks on body paragraphs, outside drawing text boxes. Contents SHALL stay in portrait and editable Mermaid drawings and their picture alternatives SHALL fit within the printable width and height of their own section.

#### Scenario: A technical report with a cover
- **WHEN** the user exports a titled report with cover, contents, page numbers and large diagram rotation enabled
- **THEN** the cover has the report title, the contents link to headings and large wide diagrams occupy landscape sections with subsequent prose in portrait
- **AND** the original Markdown and cached preview remain unchanged

#### Scenario: Authored structure and typography survive
- **WHEN** a document contains adjacent display formulas, nested lists, callouts and tables with long text
- **THEN** standalone display math stays centered in editable math paragraphs, lists retain numbering and alerts have distinct labels and fills
- **AND** tables respect explicit column proportions or use content-aware sizing with adjustable margins, header treatment and row pagination

#### Scenario: Unusable template
- **WHEN** a selected DOCX has no supported cover artwork
- **THEN** export reports a cover error and preserves the existing destination

#### Scenario: A wide editable diagram follows portrait text
- **WHEN** a document has automatic contents, a wide Mermaid diagram without a caption and subsequent prose
- **THEN** only the diagram section uses landscape when automatic rotation is enabled
- **AND** with rotation disabled the whole drawing is scaled to fit portrait
- **AND** both exports retain editable nodes and connectors and the following prose is in portrait

### Requirement: Repeated DOCX footnote cross-references
The built-in DOCX writer SHALL emit one native reference per referenced footnote definition. Later uses SHALL point to the first mark and supply its superscript number for readers that do not refresh fields.

#### Scenario: A reader numbers the first two uses of the same note
- **WHEN** a document cites B, B, A in that order, defines A before B and also contains ordinary superscript text
- **THEN** with or without a cover the visible citations are 1, 1, 2 and the note bodies are B then A
- **AND** no third native mark, empty note or conversion of ordinary superscripts to notes occurs

### Requirement: Word and PDF delivery review
An explicit DOCX or PDF action SHALL review a fixed in-memory snapshot before writing. It SHALL show unsaved state, backend, applicable page and contents settings, image risks and structure or layout guidance for headings, formulas, footnotes, diagrams and large tables. Users SHALL be able to inspect reported issues, locate them in matching source, continue or cancel. Review SHALL NOT save a draft or fetch remote images.

#### Scenario: Review a mixed unsaved article
- **WHEN** a dirty article contains a heading gap and a missing local image
- **THEN** review identifies those locations and cancellation leaves the article and destination unchanged

#### Scenario: Stale article
- **WHEN** a reviewed document has changed or another document is active
- **THEN** locating a finding cannot move the caret in unrelated text or write unreviewed content

### Requirement: Recoverable delivery
DOCX and PDF export SHALL protect the source, preserve the old destination on write failure, retain conversion and fallback reporting, offer retry, and allow opening or revealing a successful output.

#### Scenario: Retry a failed export
- **WHEN** a chosen output is not writable
- **THEN** the failure is visible and another attempt can use a different destination without modifying the source

#### Scenario: Inspect a completed file
- **WHEN** conversion and file replacement succeed
- **THEN** the result identifies the output and offers actions for the file and its folder

### Requirement: Readable desktop review
The desktop delivery review SHALL wrap or scroll detailed guidance so that the summary, issue text and actions remain reachable at desktop scaling.

#### Scenario: Inspect a mixed article at 125 percent
- **WHEN** a writer reviews a PDF or DOCX containing several findings on Linux at 125 percent scale
- **THEN** the complete summary and current issue are accessible and cancelling leaves the document and destination unchanged
