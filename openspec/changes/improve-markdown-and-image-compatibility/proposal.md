## Why

Real-machine testing of `markdown-full-compatibility-test.md` exposed several compatibility and presentation defects:
1. Failed preview-image error cards truncate both their error label and filename to `...` / `...` even inside a wide column due to a GPUI `TextLayout` truncation caching bug.
2. Root `Cargo.toml` omits explicit `bmp`, `ico`, and `tiff` features on `image`; `IMAGE_EXTENSIONS` omits `.ico` and `.apng`; `image_transfer` omits ICO sniffing; and `preview_image::looks_like_svg` only inspects the first 64 bytes (missing XML+DOCTYPE SVG prologs).
3. Blockquote-nested fenced code and math blocks (`> ```python ... > ``` `) lose their blockquote container in preview/export and leak `> ` markers plus `> ``` ` in Visual Edit.
4. Multiline list items containing indented continuation images (`  - text\n\n    ![alt](url)`) render raw Markdown in Visual Edit because stripping the list marker causes `pulldown-cmark` to misparse the 4-space continuation line as an indented code block.

## What Changes

- Fix GPUI `TextLayout` (`vendor/zed/crates/gpui/src/elements/text.rs`) to cache `truncate_width` alongside `wrap_width` and avoid mutating captured `runs` across multi-pass Taffy measurement.
- Explicitly enable `bmp`, `ico`, and `tiff` on root `image` in `Cargo.toml`; add `ico` and `apng` to `IMAGE_EXTENSIONS`, add ICO magic-byte detection to `src/image_transfer.rs`, and widen `preview_image::looks_like_svg` to 512 bytes.
- Route blockquote-nested code and math blocks into `BlockQuote.children` in `src/lib.rs`, and support quote-prefixed fenced code blocks in Visual Edit (`fenced_payload_ranges` + `QuotedCodePayload` display/edit projection matching `IndentedCodePayload`).
- Preserve list-item container context when deriving Visual Edit `inline_runs` for multiline `ListItem` blocks so indented continuation paragraphs and images render cleanly.

## Capabilities

### Modified Capabilities

- `image-file-viewing`: Recognize `.ico` and `.apng` alongside existing supported local image extensions and ensure unreadable/unsupported preview-image cards display legible text.
- `markdown-editing`: Render blockquote-nested fenced code blocks and list-nested continuation images accurately across Preview and Visual Edit without breaking source-backed editing.

## Impact

- `vendor/zed/crates/gpui/src/elements/text.rs`, `Cargo.toml`, `src/storage/resources.rs`, `src/image_transfer.rs`, `src/app/preview_image.rs`, `src/lib.rs`, `src/model.rs`, `src/visual.rs`, `src/block_edit.rs`, `src/auto_pair.rs`, `src/app/preview.rs`, `src/app/editing.rs`.
- Preserves cached-per-version document invariants and source-backed editing.
