## 1. Publishing workspace

- [x] 1.1 Preserve left alignment on quotes and manual breaks and restore themed cell padding in Word. Check both paths in the browser self-test and verify the regenerated bundle.
- [x] 1.2 Fit native Word tables to the text column including cell margins. Verify the width in Word.

## 2. Built-in DOCX

- [x] 2.1 Add balanced cell margins for pipe and HTML tables. Verify both with Rust package tests including column alignment.
- [x] 2.2 Use Microsoft YaHei for Windows document text and retain code and equation typography. Verify generated styles and existing equation tests.
- [x] 2.3 Write authored preview breaks as Word line breaks. Verify with a multi-line quote containing inline formatting and math.

## 3. Integration

- [x] 3.1 Exercise a multi-page report with both exporters, compare Word formatting and equation counts, and run workspace tests and strict OpenSpec validation.
