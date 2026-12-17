## 1. Scanner fix

- [x] 1.1 Add a shared helper in `src/parse.rs` that returns the end of the next literal-text run and consumes an unterminated `<` at the scan position, so scanning can never stall on `find('<') == Some(0)`.
- [x] 1.2 Use it in `HtmlPreviewBuilder::finish()` so an unterminated tag is emitted as literal text and the index always advances.
- [x] 1.3 Use it in `HtmlTableParser::parse()` so a malformed table fragment falls back instead of stalling.

## 2. Regression coverage

- [x] 2.1 Add unit tests in `src/parse.rs` covering raw-HTML fragments that end inside a tag on the preview-parts path and the table-grid path, with a watchdog so a regression fails the suite instead of hanging it.
- [x] 2.2 Assert the unterminated `<` and the bytes after it stay literal text, and that complete tags keep their existing parsed behavior.

## 3. Verification

- [x] 3.1 Run the root-package suite (`cargo test`) and confirm the new regressions pass and the existing HTML preview/table tests stay green.
- [x] 3.2 Confirm derived state is still computed once per document version behind `Arc` — no per-keystroke recomputation is introduced.
