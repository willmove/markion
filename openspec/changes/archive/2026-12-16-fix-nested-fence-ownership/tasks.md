## 1. Reproduce and fix nested ownership

- [x] 1.1 Reproduce LNX-076-05 and LNX-076-06 with focused tests using both open and closed inputs from 6ec632d.
- [x] 1.2 Restore quoted child order and disjoint list and code ranges. Check same-line and continuation fences in preview and Visual Edit.
- [x] 1.3 Keep code out of footnote prose. Verify link targets, payload bounds and content following the fence.

## 2. Verify the source change

- [x] 2.1 Run focused and workspace tests, formatting, source-range probes and strict OpenSpec validation.
- [x] 2.2 Exercise saved edits and undo on X11 and record the source check in preflight. Track the subsequent main build by commit for separate DEB and AppImage acceptance.

## Verification on UOS X11 (2026-12-16)

Both regression tests failed on the original implementation. The quoted item started at 0 after coverage reached 13. The footnote covered 28..58 while the code covered 49..58. After the fix, 17 focused tests passed, including incremental versus fresh derivation across UTF-8 insertion points. The workspace passed 2,586 tests and all five ignored tests passed separately. Formatting, Clippy (existing warnings), MarkNice bundle and fixture checks passed.

All 1,760 debug derivations had contiguous ranges. Six local X11 scenarios covered the four recorded files plus CRLF tilde fences and continued footnote prose. All 34 whole-file comparisons matched. See the [preflight record](../../../../docs/verification/release-v0.7.6-preflight.md) for the separate packaged retest.
