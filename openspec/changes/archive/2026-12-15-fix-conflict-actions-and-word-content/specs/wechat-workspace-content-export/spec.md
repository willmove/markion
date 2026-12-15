## ADDED Requirements

### Requirement: Browser Word export distinguishes metadata, prose and footnotes
Save as Word SHALL exclude delimited opening YAML metadata from article text and navigation and preserve referenced Markdown footnotes as native Word references and bodies. It SHALL use the captured browser document and leave source, preview and unrelated exports unchanged.

#### Scenario: Metadata precedes the title
- **WHEN** an article begins with a closed YAML mapping containing title and author before the article headings
- **THEN** the cover and table of contents use the article headings and layout choices without metadata text in the body or contents

#### Scenario: Code and separators are content
- **WHEN** syntax resembling metadata or footnotes occurs in code, or an opening rule lacks closing metadata
- **THEN** the content remains visible and no spurious footnote is created

#### Scenario: Footnotes accompany formatted text
- **WHEN** an article with a named footnote and its definition is exported
- **THEN** the DOCX contains a native footnote reference linked to a readable definition and retains surrounding text and formatting
- **AND** unresolved references remain readable
