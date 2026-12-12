## ADDED Requirements

### Requirement: Mixed clipboard representations preserve paste intent

When the clipboard also offers a bitmap preview, Paste as Plain Text SHALL prefer the Unicode string and ordinary paste SHALL preserve usable spreadsheet or rich text data. Image-only clipboard content SHALL retain the managed image import flow.

#### Scenario: Spreadsheet plus bitmap
- **WHEN** a document receives a rectangular TSV grid with an accompanying bitmap
- **THEN** ordinary paste inserts a Markdown table and plain paste inserts the original text, each undoable in one step

#### Scenario: Formatted text plus bitmap
- **WHEN** copied formatted text has an image preview
- **THEN** ordinary paste preserves the formatted text while focused text fields receive plain text

#### Scenario: Standalone image
- **WHEN** the clipboard contains only an image
- **THEN** paste continues to import the image as an asset
