# wechat-workspace-content-export Specification

## Purpose
Export the local publishing workspace's current themed preview through clearly labeled actions that match the pinned MarkNice interface.

## Requirements

### Requirement: The current themed preview can be printed as PDF
The publishing workspace SHALL provide a user-initiated Save as PDF action that opens the browser print dialog on a hidden print document whose body is a clone of the current sanitized MarkNice preview, including the selected publishing theme, font-size offset, paragraph-spacing offset, and rendered math. The print stylesheet SHALL supply only page-box, margin, image-size, and break hints and SHALL NOT replace those inline theme styles with a generic unthemed article stylesheet. Workspace chrome, the phone bezel, and toolbars SHALL NOT appear in the print document. The action SHALL NOT call Markion's native or Pandoc PDF exporter, SHALL NOT send article HTML to a Node service, and SHALL report that the print dialog was opened rather than that a PDF file was saved. Completing, cancelling, or failing the action SHALL NOT mutate the Markion document.

#### Scenario: PDF print preserves the current MarkNice presentation
- **WHEN** the user changes theme or typography offsets and invokes Save as PDF
- **THEN** the print document contains the current sanitized preview HTML
- **AND** its inline heading, paragraph, and accent styles still reflect the selected theme and offsets
- **AND** those styles are not overwritten by a generic print article stylesheet

#### Scenario: Print dialog is the save mechanism
- **WHEN** the current preview has renderable content and the user invokes Save as PDF
- **THEN** the workspace opens the browser print dialog on the print document
- **AND** the status tells the user to choose Save as PDF in that dialog
- **AND** the workspace does not claim that a file was written to disk

#### Scenario: Empty content does not open print
- **WHEN** the current browser editor has no renderable content and the user invokes Save as PDF
- **THEN** no print dialog is opened
- **AND** the workspace shows a localized empty-content message

#### Scenario: Print output excludes workspace chrome
- **WHEN** Save as PDF runs while phone preview is active
- **THEN** the print document contains the article clone without the phone frame, notch, formatting toolbar, or session disclosure banner

#### Scenario: Browser PDF is distinct from Markion native PDF
- **WHEN** the workspace presents the Save as PDF control or its documentation
- **THEN** the action is identified as printing the MarkNice preview
- **AND** it is not presented as Markion's Export → PDF native or Pandoc writer

#### Scenario: Print does not change the Markion document
- **WHEN** Save as PDF succeeds, the user cancels the print dialog, or print setup fails
- **THEN** the active Markion document remains byte-identical to its prior state
- **AND** its version, selection, dirty state, undo history, and derived-cache identities remain unchanged

### Requirement: Export control labels track the pinned MarkNice editor actions
The workspace export controls SHALL use localized labels equivalent to the pinned MarkNice editor actions for copying Markdown, saving HTML, saving Word, and saving PDF, including accessible names. Existing safety, embedding, and offline-bundle contracts for HTML and DOCX SHALL remain in force.

#### Scenario: HTML and Word actions keep MarkNice wording
- **WHEN** the workspace is shown in Simplified Chinese
- **THEN** the themed HTML download is labeled as saving HTML rather than a generic “download HTML”
- **AND** the browser DOCX action is labeled as saving Word

#### Scenario: PDF joins the same export toolbar
- **WHEN** the preview toolbar is shown
- **THEN** Save as PDF appears with Copy Markdown, Save as HTML, Save as Word, and Copy to WeChat
- **AND** each control has a localized accessible name

### Requirement: Save as Word preserves diagram and formula layout
The browser Word export SHALL write supported equations as editable native Office Math in the main document, including scripts, fractions, radicals, large operators, limits, accents, styled symbols, matrices, cases and multiline equations. Inline formulas SHALL remain with their prose. Display math SHALL have a dedicated centered layout. Only an expression that cannot be faithfully converted SHALL use a high-resolution image, retaining readable source if rendering also fails. Diagrams SHALL remain self-contained proportional images. Conversion SHALL stay offline in the browser and preserve the captured themed article and its safe resource policy.

#### Scenario: Download during rendering
- **WHEN** the user immediately saves a document containing a Mermaid diagram, an inline formula and a display fraction as Word
- **THEN** the captured document contains one diagram image and two editable equations without external renderer dependencies or temporary session references

#### Scenario: Invalid content remains in the document
- **WHEN** one expression cannot be rendered
- **THEN** the downloaded article contains its source and still includes the other rendered content

#### Scenario: Editable equations and images coexist
- **WHEN** the themed article contains equations inside text and tables, a fenced matrix, a supported drawing-only formula and an image
- **THEN** the supported equations are native structures without duplicate pictures, the drawing-only expression uses an embedded image, and the surrounding article keeps its formatting and order

### Requirement: Save as Word keeps quote alignment and table padding

The publishing workspace SHALL left-align normally justified blockquote text and prose containing manual line breaks when saving Word documents. Header and data cells SHALL retain positive horizontal padding from the selected theme. These rules SHALL hold whether or not an editable formula appears elsewhere in the article. Ordinary uninterrupted paragraphs SHALL retain their theme alignment and display equations SHALL remain centered.

#### Scenario: A report starts with multiple lines of quoted metadata
- **WHEN** a themed report contains a quote with manual breaks followed by ordinary prose and a supported equation
- **THEN** Word displays the quoted lines left aligned without stretching short lines and preserves their bold labels and breaks
- **AND** the prose keeps its theme alignment and the equation is editable

#### Scenario: Tables keep their insets across Word export paths
- **WHEN** the user saves a themed article containing a table, then adds an editable formula and saves again
- **THEN** both documents leave space between the text and the left and right borders of header and data cells
- **AND** the native Word table retains explicit column alignment and fits the text column including its insets

### Requirement: Local Word layout controls and consistent native documents

Save as Word SHALL create native OOXML from the sanitized article with or without equations. Browser-local settings SHALL allow theme defaults or overrides for body font, size, spacing, indentation, cover artwork and text, navigation, page fields, wide diagrams, table headers and cell margins. The export SHALL preserve theme accents, editable lists, equations and heading styles. It SHALL omit publishing-only direction marks and render Markdown alert labels as themed notices.

#### Scenario: A themed article with a technical cover
- **WHEN** the user selects a local cover image or a DOCX with a full-page cover picture, sets the title and saves Word
- **THEN** the artwork and editable title appear on a separate cover without importing other document parts, changing the preview or transmitting the file

#### Scenario: Consistent pagination
- **WHEN** an article with tables, alerts and diagrams is saved before and after adding an equation
- **THEN** both documents use the same native styles, table layout and orientation rules and the later document includes editable math

#### Scenario: Saved content stays isolated
- **WHEN** a user changes settings while an export is running
- **THEN** the export uses its original snapshot and no session references or local paths are written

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

### Requirement: The themed article retains notes and excludes opening metadata
The browser preview, saved HTML and PDF print document SHALL omit closed opening YAML metadata and show numbered references and readable footnote bodies without changing the Markdown input.

#### Scenario: Repeat a note in the article
- **WHEN** an article with title metadata references a defined note twice
- **THEN** both references display the same number and the body appears once in preview, HTML and print

#### Scenario: Literal text is preserved
- **WHEN** an article contains a code example with footnote syntax or a leading rule without closed metadata
- **THEN** that content remains visible as authored
