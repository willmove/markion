## 1. Reproduce and preserve compatibility

- [x] 1.1 Check merged main, replay the legacy profile and collect a Linux long-draft baseline.
- [x] 1.2 Preserve existing Source/Split ownership and test persistence, dispatch, capture and reset.

## 2. Continuous writing

- [x] 2.1 Trace and bound repeated visual work after distant jumps without changing source or cache semantics.
- [x] 2.2 Add deterministic regression coverage for viewport behavior, repeated edits and undo.

## 3. Other desktop regressions

- [x] 3.1 Keep the complete review summary and actions reachable and test cancel and navigation.
- [x] 3.2 Restore pristine untitled undo state without losing dirty work and cover history transitions.

## 4. Verification

- [x] 4.1 Run focused tests, formatting, workspace tests, builds, Clippy and strict OpenSpec validation.
- [x] 4.2 Replay the desktop scenarios on optimized binaries, verify saved bytes, write evidence and check residual risks.

Evidence is recorded in `docs/verification/linux-writing-regressions-2026-12-17.md`.
