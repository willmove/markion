## 1. Reproduce and fix

- [x] 1.1 Add a rendered GPUI regression for MAC-01 and confirm it fails on the candidate.
- [x] 1.2 Resolve hidden inline selection edges in both drag directions without changing click placement or document caches.
- [x] 1.3 Cover partial, mixed and nested formatting, clipboard and undo behavior and table cells.

## 2. Validate

- [x] 2.1 Run the focused tests, workspace suite, formatting, Clippy and strict OpenSpec validation.
- [x] 2.2 Verify the rebuilt macOS app with real pointer and keyboard events, inline formatting and aligned tables. Record byte comparisons and undo checks.
