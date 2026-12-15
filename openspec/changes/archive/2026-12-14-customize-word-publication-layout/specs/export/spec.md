## MODIFIED Requirements

### Requirement: User-facing DOCX export options
DOCX export options SHALL be configured in the Preferences panel rather than at export time: page size (A4, Letter, Legal), table of contents on either backend (default off in Standard), and image embedding policy (embed local images vs. text fallback, default embed). Triggering a DOCX export SHALL go directly to the save-path prompt and apply the stored options. Both the pandoc engine path and the built-in writer SHALL honor the applicable options. The options SHALL persist across sessions via the `[export.docx]` config section.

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
- **WHEN** the user triggers a DOCX export
- **THEN** no per-export options dialog precedes the save-path prompt

## ADDED Requirements

### Requirement: Built-in Word publication layouts

The built-in writer SHALL apply the selected Standard, Report or Compact layout and user overrides. A separate cover SHALL use editable text with optional local artwork from an image or the full-page picture in a DOCX cover. No template body, code, external resource or original title SHALL be imported. An invalid selected template SHALL produce a clear failure before writing the destination. Automatic contents SHALL have internal links and a Word TOC field. Optional page numbering SHALL start on the body and continue across orientation changes.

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
