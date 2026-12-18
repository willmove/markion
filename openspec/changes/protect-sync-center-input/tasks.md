## 1. Protect the covered note

- [x] 1.1 Reproduce keyboard and IME input reaching the covered note in a regression test.
- [x] 1.2 Guard mutations while preserving intentional restore and returning focus on dismissal.
- [x] 1.3 Validate the change and run focused Git and input tests.
- [ ] 1.4 Retest with a macOS candidate.

## 2. Consume captured shortcut events

- [x] 2.1 Assert that a conflicting binding is rejected without dispatch to native menus.
- [x] 2.2 Consume keys while capturing and verify normal routing after capture.
- [ ] 2.3 Retest Command-O against the macOS candidate.
