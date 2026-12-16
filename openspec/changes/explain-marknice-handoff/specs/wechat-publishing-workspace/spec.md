## ADDED Requirements

### Requirement: Visible publishing handoff
Markion SHALL disclose the snapshot time, inclusion of unsaved content, session-only browser edits and local image copy limitations before opening MarkNice. It SHALL provide native source navigation for affected images and keep the provenance visible in the browser without passing host filesystem paths as metadata.

#### Scenario: Review local images
- **WHEN** a draft includes managed images and unavailable local references
- **THEN** the writer can inspect affected images and locate their original occurrences or cancel before launch without uploading them

#### Scenario: Browser diverges from the article
- **WHEN** the writer changes the browser copy after handoff
- **THEN** the captured time and unsaved state still describe the launch snapshot and browser changes do not overwrite the document
