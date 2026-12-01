## 1. Shared text-input policy

- [x] 1.1 Match the literal surrounding asterisks at UTF-8 boundaries and verify the auto-pair tests cover Unicode, literal insertion, and existing list conversion.
- [x] 1.2 Exercise the application text-input callback in Visual Edit and Source mode and verify the exact inserted source, caret, and undo.

## 2. Crash verification

- [x] 2.1 Recheck the original pointer and keyboard steps in a Windows build and verify it inserts a space and stays open.
- [x] 2.2 Probe adjacent input and Visual Edit projection paths with mixed-script text and delimiter edits. Capture any reproduced failures and verify their fixes with focused regressions.
