## MODIFIED Requirements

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
