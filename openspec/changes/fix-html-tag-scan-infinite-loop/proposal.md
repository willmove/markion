## Why

An unterminated HTML tag inside a raw-HTML block makes the shared HTML-parts scanner spin forever on the UI thread. When `pulldown-cmark` ends an `Event::Html` piece in the middle of a tag (for example an SVG/XML file whose third line ends with `  <path `), `find_html_tag_end` returns `None`, the scanner falls into its text branch, `find('<')` returns `Some(0)`, and the index never advances. In the field this froze Markion 0.7.6 at startup with the window completely unresponsive while one core burned 100% in user mode.

## What Changes

- Make `HtmlPreviewBuilder::finish()` consume an unterminated `<` as literal text so the scan always advances.
- Make `HtmlTableParser::parse()` consume an unterminated `<` the same way, so a malformed table falls back instead of stalling.
- Add regression coverage for HTML fragments that end inside a tag, on both the preview-parts path and the table-grid path.
- Non-goals: changing `find_html_tag_end` semantics for its other callers, enforcing the "data documents skip Markdown derivation" rule at the model layer (tracked separately), or redesigning HTML/table rendering.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing`: HTML preview decomposition SHALL always terminate and SHALL keep unterminated tag text source-faithful.
- `html-table-rendering`: malformed or unterminated table markup SHALL fall back safely instead of stalling derivation.

## Impact

- Affected code: `src/parse.rs` (`HtmlPreviewBuilder::finish`, `HtmlTableParser::parse`) and their unit tests.
- No public API, storage-format, or dependency changes.
- Invariant preserved: derived Markdown state (preview blocks, outline, stats) is still computed once per document version and shared via `Arc`; this change adds no per-keystroke recomputation and does not touch the caching or highlighting invariants.