## 1. Reproduce and correct LNX-076-01

- [x] 1.1 Add failing document-level regressions for the exact 11-byte input and the original 04-rendering.md, plus reference and payload boundary coverage.
- [x] 1.2 Isolate code parsing from synthetic definitions while preserving prose resolution and the versioned cache.

## 2. Verify

- [x] 2.1 Run the focused regressions, workspace checks, formatting and strict OpenSpec validation.
- [x] 2.2 Verify both documents on Linux X11 using isolated profiles, including file-tree open and edit persistence, and record the results.

## Verification notes (2026-12-16)

- Before the fix, the two [UOS X11 inputs](../../../../docs/verification/release-v0.7.6/030af93/linux-uos-x11.md) reproduced the same out-of-bounds ends in Rust tests (19 for 11 bytes, 1019 for 1011). A CRLF document with a link definition and a tilde fence failed at 96 for 67 bytes.
- All six focused tests passed, including the existing open-fence test. The five new tests cover both recorded inputs, a reference link with CRLF and Chinese text, fenced math, and a nested fence with a resolved link in the same footnote.
- A local derivation probe combined four definition prefixes, eleven container layouts, five fence openers and eight payloads. The 030af93 source produced 1,560 slice panics, 160 quote-overlap debug assertions and 40 passes. The fixed source produced 1,600 passes and the same 160 debug assertions. No slice panic remained. The probe also checked run bounds and UTF-8 slicing.
- Separate follow-up for the existing debug assertion in `build_visual_blocks` at `src/visual.rs:965`. An opening fence on the same line as a quoted list marker reproduces it without definitions, even with a closing fence. Check visual row ordering and overlapping quote ranges in a separate change. The minimal input below is independent of LNX-076-01.

~~~~markdown
> - ```
>   x
~~~~

- UOS 25, DDE/KWin X11, isolated XDG profiles with network disabled. OS input opened both files directly and through the file tree in local Linux builds. In Visual Edit, inserting q after the final payload character, saving, undoing once and saving restored the exact originals (11 and 1,011 bytes). Read and Visual Edit switching succeeded. The first tab's unsaved edit survived opening the fixture in a second tab and saved to the original tab only.
- With recovery-only autosave enabled, the minimal input produced a snapshot containing the unsaved q. After terminating only the isolated PID and restarting the same profile, Restore kept the file unchanged until Save wrote the expected 12 bytes and retired the snapshot.
- Local process SHA-256 values were `dfd26a21a42add68486c836c137bac219c92ae1d1e241699c6dbb219df204375` (direct opens and minimal tree case) and `8f150b033e0b2a9ca583e1e0f21991fcbc11bc61846bd539a5f82de12c76bfb5` (workspace build, full tree case and recovery). These are development checks. Historical candidate results remain attached to 030af93.
- Rust 1.100.1 on Linux, `cargo test --locked --workspace --no-fail-fast` passed 2,584 tests with five ignored. Three PDF tests initially needed a writable target/tmp, provided by a private mount for the full rerun. All five ignored tests then passed explicitly with Pandoc 3.14, XeTeX from TeX Live 2026, the repository image and the read-only GitHub release check.
- Formatting, Clippy (existing warnings), MarkNice verification (29 files), strict OpenSpec 1.13.0 validation, fixture checks and Git whitespace checks passed.
