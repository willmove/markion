## 1. Conflict actions

- [x] 1.1 Give the prompt distinct results and reject stale document targets. Verify button roles and choice handling with Rust regression tests.

## 2. Word export

- [x] 2.1 Separate opening YAML and tokenize notes in the Word snapshot. Verify literal syntax, article title and unclosed delimiters.
- [x] 2.2 Emit native footnotes and update pinned asset hashes. Verify the DOCX parts, references, note contents and unchanged preview in the browser self-test.

## 3. Integration

- [x] 3.1 Run the workspace tests, bundle verification and strict OpenSpec validation. Record candidate-specific desktop results separately after rebuilding.
