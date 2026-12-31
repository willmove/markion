# MAC-01 verification

Tested on macOS 27.2.1 arm64 with isolated profiles and disposable copies of the fixtures. The baseline was `5ef27ce63bd74a1b68d44839f14bcf4381b0c484`. The local executable built with `cargo build --locked --bin markion` had SHA-256 `3ef3e6bc1d5e01722d381b6ebb014e55d0622daa4d8e8bf03d3b52905a4ae551`. This run did not validate new distribution packages.

## Regression

1. In Visual Edit with inline syntax hidden, open `01-editing.md` and drag across only **bold 中文** before the punctuation, in both directions. Before the fix the rendered test selected bytes `9..22` instead of `9..20` in the reduced paragraph.
2. Check Cmd+C, context-menu Copy and Cmd+X. The clipboard must contain only `bold 中文`. Undo the cut before replacing the text.
3. Type `8` over the selection and save. The fixture now contains `**8**、` and matches the 300-byte expected file. Undo once and save to recover the original 310 bytes.

## Results

- All 55 native edit cases matched the complete expected files after saving and the originals after undo. The four clipboard checks also passed. Repeated runs are counted once.
- The 24 prose cases covered full and partial drags, double-click, keyboard selection, cut, deletion, Simplified Pinyin composition, emphasis, strong emphasis, strikethrough, highlights, inline code, link labels and selection across runs. A link trial lost focus and was excluded. Both directions passed with explicit unmodified mouse events, preserving the destination and title.
- The 31 table cases included aligned and wrapped cells, formatted cell contents, navigation, ragged and empty cells and CRLF. In `03-tables.md`, clicking between 后 and 一 or moving left twice from the end and typing `8` produced `最后8一格`.
- `cargo test --workspace --locked` passed 2,767 tests with 5 ignored and no failures. Focused runs passed all 4 new tests and 100 tests matching `table`. Counts overlap with the workspace suite.
- `cargo fmt --all -- --check` and `cargo clippy --workspace --locked` succeeded. Clippy reported existing warnings.
- Strict validation passed using OpenSpec 1.13.0 from the quality workflow. Global 1.14.1 flagged the same 82 items on the baseline and before archival for long requirements.
