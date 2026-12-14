## ADDED Requirements

### Requirement: DOCX embeds rendered Mermaid diagrams

Desktop DOCX export SHALL place supported Mermaid fences in document order as self-contained, proportionally sized images when embedding is enabled. A renderer failure or the text-only image policy SHALL retain readable diagram source. Other code fences SHALL keep their code formatting.

#### Scenario: Diagram in a document with code
- **WHEN** Markdown contains a valid Mermaid flowchart and a Rust fence
- **THEN** Word shows the diagram and Rust code in order

#### Scenario: Unavailable diagram
- **WHEN** one Mermaid diagram is invalid or image embedding is disabled
- **THEN** Word contains its source and the rest of the export succeeds

## MODIFIED Requirements

### Requirement: Built-in DOCX fallback renders math as OMML
The built-in DOCX writer SHALL convert supported inline and display math into OMML (`m:oMath` / `m:oMathPara`) so equations open as native editable Word equations. When conversion cannot preserve the layout and embedding is enabled, the writer SHALL embed a rendered formula with its LaTeX description if the native renderer accepts it. Otherwise the math zone SHALL contain the authored LaTeX source without a prefix. Each failure SHALL be local.

#### Scenario: Display math becomes a native equation
- **WHEN** a document contains a supported `$$`-fenced formula
- **THEN** `word/document.xml` contains an `m:oMathPara` representing the formula

#### Scenario: Formulas beyond the editable subset
- **WHEN** an inline or display formula outside the editable subset can be rendered and embedding is enabled
- **THEN** the equation appears inline or centered as appropriate with its source available as alternative text

#### Scenario: Unconvertible math preserves its source
- **WHEN** neither conversion nor image embedding can provide the formula
- **THEN** the math zone text is the byte-identical authored LaTeX and the export succeeds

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
- **WHEN** a document with a Mermaid fence is exported to Markdown, LaTeX, PDF, PNG, or JPEG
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
