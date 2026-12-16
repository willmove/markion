## 1. Correctness and regression tests

- [x] 1.1 Encode repeated DOCX references and test native mark count, repeat targets, numbering and ordinary superscript.
- [x] 1.2 Refresh X11 XIM caret placement and test coordinates and input lifecycle.
- [x] 1.3 Fix preview event sequencing and test same-frame valid and missing links and drag selection.

## 2. Verification

- [x] 2.1 Run workspace tests, formatting, lint, fixture checks and strict OpenSpec validation.
- [x] 2.2 Verify the three fixes locally and record the package retest plan for the new main build.
- [x] 2.3 Install the new main DEB in a private root, mount the AppImage, retest on X11 and record evidence and remaining limits.

The [8af60ff report](../../../../docs/verification/release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md) records 44 passing variants for the three fixes. The extra focus-transfer checks found LNX-076-07 on both packages and the old build. Keep release blocked pending separate investigation.
