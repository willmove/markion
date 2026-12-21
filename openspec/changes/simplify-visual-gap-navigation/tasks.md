## 1. Table boundaries

- [x] 1.1 Reproduce upward navigation and misplaced input on rows without a closing pipe in GPUI, then verify that caret paint and typing agree for both LF and CRLF.

## 2. Visual navigation

- [x] 2.1 Skip structural stops for arrows and Shift selection, retaining explicit clicks and full-height additional empty lines. Verify paragraph, table and mixed-block crossings.
- [x] 2.2 Provide a non-mutating Down exit at terminal tables. Verify subsequent typing, cancellation, undo and existing Enter behavior.

## 3. Integration

- [x] 3.1 Run the automated app and library tests, format and spec checks, and Windows desktop checks for the reported case, block navigation and issue #158.

## Verification

- `cargo test --locked --offline --lib --bin markion --no-fail-fast` passed 917 library tests and 1,135 application tests with four ignored. This includes LF and CRLF, Shift selection, IME commit and cancellation, undo and all seven issue #158 regressions.
- Windows desktop checks covered the original Chinese GFM sample and a longer following paragraph. Up reached the last cell and continued into the row above. Editing the cell and clicking the separator produced distinct edits. Saved Markdown preserved the following paragraph.
- A new untitled document with `/table`, final-cell Enter, Up and Chinese input kept both table rows intact. Tab added a row and Shift+Enter inserted `<br>` inside a cell. Separate checks covered the terminal table exit, repeated clicks after undo, authored blank lines, headings, Source and Split.
- The Windows checks used an isolated development build and test documents. IME preedit was exercised through GPUI tests.
