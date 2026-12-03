## ADDED Requirements

### Requirement: Reviewed Word conversions SHALL open as unsaved Markdown drafts

When the user accepts the native conversion report, Markion SHALL open the converted content in a separate editable, unsaved Markdown tab without requesting a destination. The draft SHALL preserve supported embedded images and use the source stem as the suggested filename. Save and close SHALL use the ordinary unsaved-document lifecycle. Content loss SHALL still require explicit acceptance. If embedding images would exceed the generated Markdown size limit, the report SHALL explain the limit and offer the existing managed Markdown and asset save flow.

#### Scenario: The user reviews an import before choosing where to save

- **WHEN** the user accepts the conversion report for a supported DOCX
- **THEN** the converted content opens immediately in a new dirty tab
- **AND** the source Word file and existing tabs retain their contents
- **AND** the user can edit the draft and choose a Markdown path later

#### Scenario: The user declines the conversion report

- **WHEN** the user cancels the conversion report
- **THEN** no draft, Markdown file, or asset directory is created

#### Scenario: The draft contains embedded images

- **WHEN** the conversion includes supported embedded images within draft limits
- **THEN** the images render before saving
- **AND** the saved Markdown retains its images when moved

#### Scenario: Embedded images exceed the draft size limit

- **WHEN** embedding the converted images would exceed the generated Markdown byte limit
- **THEN** the report explains how to save the Markdown and images separately
- **AND** declining the report leaves the source and destination directories untouched

### Requirement: Dropped Word files SHALL use native Word import

Markion SHALL route regular files with a case-insensitive `.docx` extension dropped onto editor or preview panes through the same validation, review, and draft-opening flow as File → Import Word. Multiple Word files in one drop SHALL be reviewed sequentially in drop order. Other file types SHALL retain their existing drop behavior.

#### Scenario: A Word file is dropped onto the editor

- **WHEN** the user drops a supported `.DOCX` file onto the editor
- **THEN** the native conversion report appears for that file
- **AND** accepting the report opens its Markdown draft

#### Scenario: A drop contains multiple Word files

- **WHEN** the user drops multiple DOCX files together
- **THEN** each file is processed once in drop order
- **AND** declining one report allows the following file to be reviewed

#### Scenario: An invalid Word file is dropped

- **WHEN** a regular file with a DOCX extension fails package validation
- **THEN** the importer uses the existing localized Word import error
- **AND** no draft opens for that file
