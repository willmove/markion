## ADDED Requirements

### Requirement: Word and PDF delivery review
An explicit DOCX or PDF action SHALL review a fixed in-memory snapshot before writing. It SHALL show unsaved state, backend, applicable page and contents settings, image risks and structure or layout guidance for headings, formulas, footnotes, diagrams and large tables. Users SHALL be able to inspect reported issues, locate them in matching source, continue or cancel. Review SHALL NOT save a draft or fetch remote images.

#### Scenario: Review a mixed unsaved article
- **WHEN** a dirty article contains a heading gap and a missing local image
- **THEN** review identifies those locations and cancellation leaves the article and destination unchanged

#### Scenario: Stale article
- **WHEN** a reviewed document has changed or another document is active
- **THEN** locating a finding cannot move the caret in unrelated text or write unreviewed content

### Requirement: Recoverable delivery
DOCX and PDF export SHALL protect the source, preserve the old destination on write failure, retain conversion and fallback reporting, offer retry, and allow opening or revealing a successful output.

#### Scenario: Retry a failed export
- **WHEN** a chosen output is not writable
- **THEN** the failure is visible and another attempt can use a different destination without modifying the source

#### Scenario: Inspect a completed file
- **WHEN** conversion and file replacement succeed
- **THEN** the result identifies the output and offers actions for the file and its folder

## MODIFIED Requirements

### Requirement: User-facing DOCX export options
DOCX export options SHALL be configured in the Preferences panel rather than at export time: page size (A4, Letter, Legal), table of contents on either backend (default off in Standard), and image embedding policy (embed local images vs. text fallback, default embed). Triggering a DOCX export SHALL show the delivery review before the save-path prompt and apply the stored options. Both the pandoc engine path and the built-in writer SHALL honor the applicable options. The options SHALL persist across sessions via the `[export.docx]` config section.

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
- **WHEN** the user confirms the DOCX delivery review
- **THEN** the save-path prompt opens without requesting new export settings
