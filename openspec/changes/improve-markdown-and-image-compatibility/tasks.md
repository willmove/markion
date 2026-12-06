## 1. GPUI Truncated Text Fix

- [x] 1.1 Fix `TextLayout` in `vendor/zed/crates/gpui/src/elements/text.rs` to store/compare `truncate_width` and clone `runs` before truncation so multi-pass flex layout does not poison truncated text with `"…"`.

## 2. Image Format Completeness

- [x] 2.1 Explicitly enable `bmp`, `ico`, and `tiff` on root `image` in `Cargo.toml`; add `ico` and `apng` to `IMAGE_EXTENSIONS` (`src/storage/resources.rs`), add ICO magic-byte sniffing to `src/image_transfer.rs`, and widen `looks_like_svg` in `src/app/preview_image.rs` to 512 bytes.

## 3. Markdown Blockquote Code & List Continuation Image Fixes

- [x] 3.1 Route `CodeBlock` and `MathBlock` inside blockquotes into `quote_children` in `src/lib.rs`.
- [x] 3.2 Support quote-prefixed fenced code blocks in Visual Edit (`fenced_payload_ranges`, `VisualEditorFieldKind::QuotedCodePayload`, display/copy/edit projection) in `src/model.rs`, `src/visual.rs`, `src/block_edit.rs`, `src/auto_pair.rs`, `src/lib.rs`, `src/app/preview.rs`, and `src/app/editing.rs`.
- [x] 3.3 Preserve list-marker container context when deriving Visual Edit `inline_runs` for multiline `ListItem` blocks so indented continuation paragraphs and images render cleanly.

## 4. Verification

- [x] 4.1 Add unit and GPUI tests covering truncated error cards, local BMP/ICO/TIFF/APNG/SVG-prolog decoding, quoted fenced code blocks, and list-item continuation images.
- [x] 4.2 Run real-machine verification on `markdown-full-compatibility-test.md` and real multi-format local images.
