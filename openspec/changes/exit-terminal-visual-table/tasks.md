## 1. Implementation

- [x] Route final-cell Enter at a terminal Visual Edit table through checked paragraph insertion.
- [x] Add regressions for a newly inserted table, LF/CRLF and existing following content.
- [x] Exercise actual input after Enter, Up and existing gaps, including IME, undo and reparsing.
- [x] Protect Visual Edit input in the gap after a table, preserving existing content and navigation.
- [x] Check that pasting a Markdown image after a table retains the configured image policy and undo steps.

## 2. Validation

- [x] Run the focused GPUI regression suite on the exact candidate.
- [x] Verify insertion, save/reopen and undo in a desktop window on the exact candidate.
- [x] Verify terminal line endings, existing prose and Enter then Up with real desktop input.
