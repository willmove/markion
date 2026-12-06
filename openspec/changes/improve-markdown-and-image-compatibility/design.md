## Context

Four concrete compatibility bugs were reproduced live against `markdown-full-compatibility-test.md`:
- `TextLayout::layout` in vendored GPUI cached `TextLayoutInner` without storing `truncate_width` and passed captured `&mut runs` directly to `LineWrapper::truncate_line`. When Taffy ran a 0px sizing pass on `.w_full().min_w_0().truncate()`, `TextLayoutInner` cached `"…"` and corrupted `runs`, causing subsequent full-width passes to paint only `"…"`.
- `image 0.25` already decodes BMP, ICO, TIFF, and APNG (static first frame via PNG) in pure Rust, while AVIF (encoder-only without C `libdav1d`) and HEIC/HEIF remain out of scope. Declaring `bmp`/`ico`/`tiff` explicitly on root `Cargo.toml`, adding `ico`/`apng` to `IMAGE_EXTENSIONS`, and widening `looks_like_svg` to 512 bytes closes all pure-Rust format gaps cleanly.
- `Event::End(TagEnd::CodeBlock)` in `src/lib.rs` pushed directly to `blocks` even when `quote_depth > 0`, unlike `Table`/`ListItem`/`Paragraph`. Routing it into `quote_children` restores blockquote membership everywhere; in Visual Edit, extending `fenced_payload_ranges` to strip leading `> ` quote markers on opening/closing fences and introducing `VisualEditorFieldKind::QuotedCodePayload` (mirroring `IndentedCodePayload`) hides `> ` prefixes during syntax highlighting and re-inserts the quote prefix on Enter/paste.
- `visual_block_from_preview` stripped `block_prefix` (`  - `) before passing a multiline `ListItem` slice to `inline_runs`, causing 4-space continuation lines after a blank line to parse as indented code blocks. Parsing the full `source_range` inside `inline_runs` (filtering out events before `inline_source_range.start` and inserting a paragraph-break newline between consecutive paragraphs) keeps 1-to-1 source byte offsets while parsing continuation images properly.

## Decisions

- Fix `TextLayout` at the GPUI root cause rather than removing `.truncate()` from every error card, so all truncated labels in Markion benefit.
- Keep AVIF and HEIC/HEIF unsupported (no native C codec dependencies); rely on the fixed readable error placeholder when encountered.
- Mirror `IndentedCodePayload` for `QuotedCodePayload` so quoted code blocks remain fully source-backed and editable in Visual Edit.
