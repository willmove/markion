## MODIFIED Requirements

### Requirement: Comprehensive default Markdown example
Markion SHALL start with a clean empty draft and offer separately a structured `# Welcome to Markion` Markdown example that demonstrates the application's supported Markdown authoring syntax. The example SHALL include headings; paragraphs; emphasis, strong emphasis, strikethrough, inline code, links, and image syntax; blockquotes and thematic breaks; ordered, unordered, nested, and task lists; GFM tables; fenced code blocks; inline and display math; footnotes; the supported highlight, superscript, and subscript inline extensions; a raw HTML `<table>` that includes header cells and at least one `colspan` or `rowspan`; and other raw HTML tags that the HTML preview pipeline already renders (including emphasis/strong, a line break, a list, and `<kbd>` or equivalent). The Markdown image destination SHALL be the bundled branding raster `assets/markion.png` (or an equivalent packaged path under `assets/`) so Split Preview, Read mode, and Visual Edit can resolve the file relative to the bundled example without a saved document path or network fetch. The sample text SHALL use Markion-appropriate, self-contained language and SHALL NOT promote social-media, messaging-platform, or unrelated tool branding.

#### Scenario: Fresh document presents a broad Markdown tour
- **WHEN** the user opens the comprehensive tour from the fresh draft's gallery
- **THEN** a separate editable draft contains the block and inline examples

#### Scenario: Fresh sheet accepts the first keystroke
- **WHEN** the initial draft or the replacement for the last closed tab is shown
- **THEN** the underlying text is empty and typing inserts into that draft

#### Scenario: Welcome image resolves from bundled assets
- **WHEN** the welcome document is shown in Split Preview, Read mode, or Visual Edit and no file path is associated with the tab
- **THEN** the tour image resolves its relative destination to the packaged branding PNG using the bundled example as its base
- **AND** the preview does not present that image as a missing local file

#### Scenario: Starter content remains non-localized document text
- **WHEN** the application language is changed
- **THEN** the welcome Markdown sample remains fixed document content
- **AND** only user-interface chrome is localized

#### Scenario: Visual editing handles the example conservatively
- **WHEN** the welcome document is opened in Visual Edit mode
- **THEN** ordinary prose and list content remains source-backed and visually editable
- **AND** constructs requiring conservative source editing retain their source-editing affordance
