## Why

Formulas in a MarkNice Word download cannot be edited. Desktop DOCX also rasterizes common structures such as matrices, which makes revisions in Word unnecessarily difficult.

## What Changes

- Prefer structured Word equations in both writers, including multiline and nested expressions.
- Preserve diagrams, surrounding prose, document order and the browser's selected theme. Fall back to a high-resolution image only for an individual expression that cannot be represented reliably, then to source.
- Verify actual package contents and editing in Word.

Non-goals include changing the preview, Pandoc configuration, Word import or the format of existing files.

## Capabilities

### Modified Capabilities

- `export` — extend the built-in editable equation coverage.
- `wechat-workspace-content-export` — make the browser Word writer prefer native equations.

## Impact

Desktop conversion consumes existing cached blocks at export time. The verified offline browser bundle gains local equation and DOCX serialization using its bundled MathJax and JSZip. Browser edits stay in the browser. No extra per-keystroke work or external service is required.
