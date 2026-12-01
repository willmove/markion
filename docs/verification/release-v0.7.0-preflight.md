# Markion v0.7.0 release verification

**Status: PREPARATION. Final tag artifacts and publication checks remain PENDING. Unrun native/manual checks remain BLOCKED/NOT_RUN, not PASS.**

The comparison base is tag `v0.6.5`. The release scope is the complete `v0.6.5..1aa6948` commit set; see the [curated bilingual release notes](../release-notes/release-notes-v0.7.0.md) for the user-facing summary.

## Source and version identity

- Candidate implementation and packaging commit: `4d7b21f6a6d1bcbfe0e9a9385eaa2671acba90dc`.
- `a3b56b0` fixes the newly observed AppImage precheck failure by giving cargo-packager's cached official AppRun mode `0755` before the first appimagetool invocation. The existing post-package permission normalization and verification remain enabled. `1aa6948` applies the required rustfmt formatting to the existing compact title code. `e4f3de0` adds retries to the appimagetool download after a transient GitHub server error stopped a branch run before compilation. `4d7b21f` points the Windows quality step's `TEMP`/`TMP` at the long-path `runner.temp` directory so tests compare paths rather than 8.3 aliases.
- The release tree adds only synchronized version fields (`Cargo.toml` workspace and root package, `packager.toml`, ten Markion-controlled `Cargo.lock` entries) and release documentation.
- `cargo check --workspace`: PASS on macOS arm64 with Rust/Cargo 1.98.1.
- `cargo clippy --workspace`: exit code 0 with existing lint warnings; `cargo fmt --all -- --check`: PASS.
- `cargo metadata --no-deps`: PASS; the root app and all nine workspace members resolve to `0.7.0`.
- Candidate branch artifacts carry version `0.6.5`; they are not final `v0.7.0` assets.

## Automated and native evidence

Environment: macOS 27.2.1 arm64, Python 3.9.6, OpenSpec CLI 1.14.1. The fixture utility documents Python 3.10+ as its prerequisite; its check completed successfully with the available interpreter, but this is not relabelled as a supported-prerequisite run.

- `cargo run -p wechat-workspace --bin verify-bundle -- assets/marknice-workspace`: PASS — 23 files, 3,140,387 bytes, MarkNice `c009c1ec7e7c92f89afa5a32edcb126b5296bda7`.
- `python3 docs/testing/fixtures/prepare.py check`: PASS output — 62 cases, blank result rows and 14 documentation pages; explicitly no native tests.
- Fresh isolated fixture preparation `target/tmp/release-v0.7.0/acceptance-run-001`: PASS — 160 working files, manifest SHA-256 `ed19e977d4f540a1ff60f4f32149985bf6a59bc2edea6f88db46a7708b886ab2`; `verify --working` PASS. Native acceptance remains NOT_RUN.
- `pwsh -File scripts/verify-examples.ps1`: PASS with a repository-local portable PowerShell 7.7.0 runtime — 144 Markdown examples across eight editions, edition parity, index coverage and local references.
- Initial `cargo test --workspace`: FAILED in the root desktop binary — 978 passed, 6 failed, 2 ignored. Five failures compare `/var` temporary paths with canonical `/private/var` paths; one is the pre-existing Windows/Linux `ctrl-b` shortcut-conflict assertion running on macOS. The earlier macOS-only path/shortcut assumptions are already recorded in `openspec/changes/fix-visual-block-grip-menu-reliability/tasks.md` task 4.1; the newly added workspace-switch test repeats the same temporary-path assumption.
- Full local rerun with canonical `TMPDIR` and `--no-fail-fast`: all 52 test binaries executed; **2,458 passed / 1 failed / 5 ignored**. Only `app::tests::issue_86_shortcut_reset_clears_default_key_conflicts` still fails at `src/app/tests.rs:4989`. This is not a passing workspace-suite claim. [Windows quality run 46685990679](https://github.com/willmove/markion/actions/runs/46685990679) also FAILED: its root desktop binary had 982 passed / 5 failed / 2 ignored, with four rename tests comparing long paths against `RUNNER~1` 8.3 aliases and the workspace-switch test failing on the same identity mismatch. The macOS shortcut assertion passed on Windows. [Replacement run 46692891518](https://github.com/willmove/markion/actions/runs/46692891518) uses `runner.temp` for `TEMP`/`TMP`: the complete Windows workspace suite PASS — **2,461 passed / 0 failed / 5 ignored across 52 test binaries**. Rust formatting, Clippy and pinned MarkNice verification also passed. The overall quality run remains FAILED only at the final pre-existing OpenSpec delta error (110 passed / 1 failed), described below.
- Local `cargo build --release --bin markion`: PASS; binary SHA-256 `72bfba336062a55550b5d205cfb68061dcd6f5a65ec9a4b607aa0473c3fa3018`.
- **macOS native visual smoke (CALLBACK_REPLAY), development release binary:** PASS — real native GPUI window and renderer, isolated `HOME`/configuration/cache, `passed: true`, 9 observations, reported version `0.7.0`. Report SHA-256 `71c03c3726527dee0a84b83a44aea4b5bbfcfca8ad66e3bba4426b31f5167e38`. This injects application input callbacks, not OS mouse, keyboard or IME events.
- `openspec validate --all --strict --no-interactive`: local OpenSpec 1.14.1 FAILED on existing repository-wide validation debt (37 passed, 74 failed among 111 items), predominantly long-requirement warnings plus the pre-existing `compact-context-insert-submenu` delta error. The Windows quality run's OpenSpec 1.13.0 gate reached 110 passed / 1 failed, with only that same delta error. This release did not rewrite unrelated specifications to hide those results.
- [Main packaging run 46685990795](https://github.com/willmove/markion/actions/runs/46685990795): CANCELLED after its Linux job failed in 46 seconds on a transient appimagetool download server error, before compilation or the new permission-preparation step. The run was already unable to succeed; remaining jobs were stopped to free the queue. [Replacement run 46692891211](https://github.com/willmove/markion/actions/runs/46692891211) at `4d7b21f`: PASS — Windows x64, macOS arm64 and x64, and Ubuntu x86_64 native build/package jobs; DEB/RPM/AppImage/pacman and Windows portable ZIP resource verification; Arch userspace installation; the new pre-package AppRun permission step; post-package permission repair; and the no-GPU/no-Vulkan-driver AppImage smoke. Tag-only signing, notarization, installed-app smoke and publication jobs were skipped by design.
- Candidate arm64 DMG `Markion_0.6.5_aarch64.dmg`: SHA-256 `2c08f4ab3c4ee1bf83dd845ac56ef9ca800a5e0e07f0ffa328170204c4344fe1`. Local packaged-app launch is BLOCKED: the host's `hdiutil attach` returned permission denied and the replacement `diskutil image attach` made no progress and was stopped. Image metadata and checksum were readable; this is not recorded as an application failure or a package launch PASS.
- `git diff --check`: PASS before the release commit; the version-only lockfile diff contains exactly the ten Markion package version changes.

## Native acceptance boundaries

This host provides a macOS Apple Silicon environment only. No Windows or Linux desktop, Arch/Omarchy environment, clean installation account or virtual machine, or OS-level input-injection harness is available in this session.

- **BLOCKED, no environment:** Windows installation and real input; Linux X11/Wayland package interaction, IBus/Fcitx and real GPU/software-Vulkan desktop checks; Intel Mac native execution; Arch/Omarchy desktop interaction. CI package and smoke results are automated evidence, not these manual checks.
- **NOT_RUN, needs a clean test account or virtual machine:** previous-version signed Windows and running-AppImage upgrade chains, including dirty-document refusal and fallback behavior. Nothing was installed over the maintainer's existing application.
- **NOT_RUN, needs real OS input/external applications:** system IME, real browser CF_HTML clipboard, native dialogs, drag/resize and display scaling; MarkNice browser, WeChat and Word-viewer interoperability; real-producer DOCX qualification.
- **PENDING until the tag run:** final tagged packages, updater signatures, both manifest variants, GitHub Release, OSS mirror and both macOS installed-app smoke jobs.

The maintainer requested publication of `v0.7.0` and post-release README synchronization. No separate native-acceptance exception is inferred or claimed here; outstanding rows are not relabelled as PASS.

## Final tagged artifact and publication evidence

PENDING. This section must be updated from the actual tag workflow, GitHub Release and OSS objects before final publication is reported.
