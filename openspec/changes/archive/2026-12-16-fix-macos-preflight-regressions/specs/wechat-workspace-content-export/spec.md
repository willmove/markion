## ADDED Requirements

### Requirement: The themed article retains notes and excludes opening metadata
The browser preview, saved HTML and PDF print document SHALL omit closed opening YAML metadata and show numbered references and readable footnote bodies without changing the Markdown input.

#### Scenario: Repeat a note in the article
- **WHEN** an article with title metadata references a defined note twice
- **THEN** both references display the same number and the body appears once in preview, HTML and print

#### Scenario: Literal text is preserved
- **WHEN** an article contains a code example with footnote syntax or a leading rule without closed metadata
- **THEN** that content remains visible as authored
