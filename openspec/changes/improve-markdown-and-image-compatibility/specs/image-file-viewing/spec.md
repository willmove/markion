## ADDED Requirements

### Requirement: Supported local image extensions include ICO and APNG
Markion SHALL recognize `.ico` and `.apng` case-insensitively alongside existing supported local image extensions across workspace scans, read-only image viewing, and Markdown preview decoding, and SHALL explicitly enable `bmp`, `ico`, and `tiff` decoders in the root package manifest. Preview SVG detection SHALL scan up to 512 leading bytes so XML and DOCTYPE prologs are recognized.

#### Scenario: Local BMP, ICO, TIFF, and APNG images decode in preview and image tabs
- **WHEN** a document or image tab opens a valid local `.bmp`, `.ico`, `.tiff`, or `.apng` file
- **THEN** Markion recognizes the extension and decodes a static raster frame for display

#### Scenario: SVG with XML and DOCTYPE prolog is detected as SVG
- **WHEN** an SVG payload begins with an XML declaration and DOCTYPE header placing `<svg` past byte 64 within the first 512 bytes
- **THEN** preview image loading routes the payload to SVG rasterization instead of failing raster decoding

### Requirement: Failed preview image cards display legible truncated text
Truncated labels inside failed preview-image cards SHALL display readable localized error text and sanitized filenames across multi-pass flex layout rather than collapsing to an ellipsis alone when sufficient horizontal width is available.

#### Scenario: Missing image card shows readable label and filename in a normal column
- **WHEN** a missing or unsupported image renders its error card in a full-width preview or Visual Edit column
- **THEN** the error heading and filename render legible characters and only truncate if the string exceeds the actual container width
