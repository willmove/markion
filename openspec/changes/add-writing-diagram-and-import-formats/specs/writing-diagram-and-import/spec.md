## Purpose

Covers Phase 2 writing, academic, standalone Mermaid diagram, and lightweight rich-document import capabilities built exclusively on Markion's existing workspace dependencies.

## ADDED Requirements

### Requirement: Structured plain-text and academic formats SHALL highlight without Markdown misrendering
Files with `.log`, `.csv`, `.tsv`, `.org`, `.rst`, `.adoc`, and `.asciidoc` extensions SHALL open as `DocumentKind::Data` so they bypass Markdown parsing and use bundled whole-file syntax highlighting while `.txt` and `.text` stay `DocumentKind::Markdown`. Academic and graph source files (`.tex`, `.latex`, `.bib`, `.typ`, `.dot`, `.gv`) SHALL open as `DocumentKind::Data` and appear in the default file tree. `.mdx` and `.qmd` files SHALL open as `DocumentKind::Markdown` while preserving their extensions on Save As.

#### Scenario: CSV, Org, AsciiDoc, reStructuredText, LaTeX, and Typst files highlight cleanly
- **WHEN** the user opens a `.csv`, `.rst`, `.adoc`, `.org`, `.tex`, `.bib`, `.typ`, or `.dot` file
- **THEN** it opens as `DocumentKind::Data` in the code font with theme-mapped whole-file syntax highlighting
- **AND** it does not produce Markdown preview blocks or Markdown headings

#### Scenario: MDX and QMD files open in the Markdown pipeline and keep their extension
- **WHEN** the user opens `guide.mdx` or `report.qmd`
- **THEN** it opens as `DocumentKind::Markdown` with preview and outline support
- **AND** Save As preserves `.mdx` or `.qmd` instead of rewriting to `.md`

### Requirement: Standalone Mermaid files SHALL support live diagram preview
Files with `.mmd` or `.mermaid` extensions SHALL be classified as `DocumentKind::Diagram` and listed in the default file tree. They SHALL support `Edit`, `Split`, and `Read` modes, clamp `VisualEdit` to `Split`, render source in the code font with Mermaid syntax highlighting, and render live Mermaid SVG previews through Markion's existing `DiagramCache` and zoom/pan viewer using a per-version cached preview block.

#### Scenario: Opening a standalone Mermaid file shows live side-by-side diagram preview
- **WHEN** the user opens `architecture.mmd` while the app view mode is `VisualEdit` or `Split`
- **THEN** the rendered view mode is `Split`, showing Mermaid source on the left and the rendered Mermaid diagram on the right
- **AND** switching to `Read` displays the diagram full-pane while `Edit` displays source only

### Requirement: HTML, ODT, and EPUB documents SHALL import into Markdown drafts
The editor SHALL provide a GPUI-free, bounded importer (`markion-doc-import`) converting `.html`/`.htm`, `.odt`, and `.epub` files into Markdown using only existing workspace dependencies (`markion-html-import`, `zip`, `roxmltree`). Users SHALL be able to invoke `File → Import Document (.html / .odt / .epub)…` from both native and in-window menus or drag-and-drop `.odt`/`.epub` files onto the editor; conversion SHALL run off the UI thread and open the Markdown result in a new untitled draft tab.

#### Scenario: Importing an HTML, ODT, or EPUB file opens a Markdown draft
- **WHEN** the user imports a valid `.html`, `.odt`, or `.epub` document
- **THEN** Markion converts its structured headings, paragraphs, lists, links, or tables to Markdown on a background thread
- **AND** opens the result as a new untitled Markdown draft tab titled `<stem>.md`

#### Scenario: Malformed or oversized archives fail cleanly
- **WHEN** an `.odt` or `.epub` archive is corrupt, contains path traversal entries, or exceeds bounded decompressed size limits
- **THEN** conversion returns a structured error and reports localized failure status without altering open tabs
