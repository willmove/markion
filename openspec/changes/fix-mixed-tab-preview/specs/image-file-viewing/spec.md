## ADDED Requirements

### Requirement: Background document previews SHALL tolerate image tabs

Markion SHALL route completed Markdown previews to the document owning the pending parse, skipping read-only images. A delayed preview callback SHALL ignore a target replaced by an image.

#### Scenario: An image precedes the edited document

- **WHEN** a user types in Split Preview with a read-only image to the left of the document
- **THEN** the preview updates for the edited document and the image remains read-only

#### Scenario: An image replaces a pending document

- **WHEN** an image replaces a document before its preview timer or parse finishes
- **THEN** the callback leaves the image and other documents unchanged
