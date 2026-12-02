## 1. Editing behavior

- [x] 1.1 Reproduce the rejection through Backspace and Delete in editable views using an old platform query and LF and CRLF fixtures. Check exact source, caret, version, and undo results.
- [x] 1.2 Route synchronous editor text commands through current source ranges and the shared checked replacement path. Verify that a later explicit stale callback is rejected and that a local command can proceed after a composition becomes stale.

## 2. Verification

- [x] 2.1 Run the focused regressions, related editing and IME suites, and OpenSpec validation.
