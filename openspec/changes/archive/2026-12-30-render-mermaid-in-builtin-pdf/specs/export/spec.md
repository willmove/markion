## MODIFIED Requirements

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
