## MODIFIED Requirements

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
