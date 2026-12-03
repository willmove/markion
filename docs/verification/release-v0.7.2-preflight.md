# Markion v0.7.2 release verification

**Status: Published and verified under release-specific exception V072-EX-01.**

## Source and version identity

- Comparison base `v0.7.1`. Candidate implementation commit `5312812bf3602887d5bff187ff6db30b49eac46e`. [Candidate packaging workflow](https://github.com/willmove/markion/actions/runs/47044684134) passed on that exact commit.
- The release change updates the workspace and application versions to `0.7.2`, refreshes Markion package versions in `Cargo.lock`, updates all eight README editions, and adds these release notes and this verification record.
- Release-specific checks run on Windows; native macOS and Linux package execution depends on the tagged GitHub Actions jobs.

## Automated preflight

- Validation host on 2026-12-03: Windows 11 x64 `10.0.26300`, Rust/Cargo 1.98.1, PowerShell 7.7.0, Python 3.14.7 and OpenSpec 1.13.0.
- `cargo check --workspace` and `cargo metadata --no-deps --format-version 1` passed. Cargo metadata reported all ten Markion workspace packages at `0.7.2`.
- `cargo fmt --all -- --check` and `git diff --check` passed. `cargo clippy --workspace` exited 0 with existing lint warnings; this release does not change those code paths.
- `cargo test --workspace` passed with 2,496 passed, 0 failed and 5 ignored across 52 result groups.
- Pinned MarkNice bundle verification passed for 23 files (3,140,387 bytes), upstream `c009c1ec7e7c92f89afa5a32edcb126b5296bda7`.
- `scripts/verify-examples.ps1` verified 144 Markdown examples across eight language editions, index coverage and local references.
- OpenSpec strict validation passed all 124 items. Fixture check covered 62 case groups and 14 documentation pages; no native tests were implied by that documentation check.
- Fresh isolated run `target/tmp/release-v0.7.2/acceptance-run-001` contains 160 working files. `prepare.py verify --working` passed with fixture manifest SHA-256 `f2ea48d67f62b383cdc92dce5772fa379cbb495f0dd93dc050ccae3b303723aa`; native acceptance remained `NOT_RUN` at that stage.

## Candidate coverage

- The candidate branch packaging workflow passed on commit `5312812`. The release adds version and documentation changes on top of that implementation.
- Focused application tests added with the implementation cover reviewed Word imports opening as dirty, pathless drafts; suggested filenames; embedded image data; oversized-import fallback; DOCX drop routing and sequential review; empty-source Visual Edit insertion rows; and Compact drag/double-click behavior.
- No manual installed-package acceptance is claimed from unit or callback tests.

## Coverage outstanding before tagging

- Clean NSIS installation, macOS and Linux desktop package checks, final tagged installed-package checks and previous-version signed upgrade paths require their respective environments and final artifacts.
- Full real-input coverage, browser clipboard, MarkNice/WeChat/Word, real-producer DOCX and complete theme × language × scaling matrices are not run in this local preflight.
- The tagged workflow, updater signatures, public `update.json`, GitHub Release and OSS mirror are pending.

## Release-specific exception V072-EX-01

The maintainer requested GitHub publication and git push for this release in the current session. With no separate manual native-test environments available, this release proceeds with a scoped exception for unavailable clean NSIS installation, macOS/Linux desktop and Gatekeeper first-launch checks, previous-version signed upgrades and fallback variants, unrun real-input and browser clipboard variants, the MarkNice/WeChat/Word and real-producer DOCX matrices, and the complete theme, language and OS display-scaling matrix.

No previous release's exception is inherited. Unrun cases retain their actual status and are not relabeled as passes. Automated preflight, final packaging, CI quality, native CI smoke checks, signing, public assets and the OSS mirror still require verification.

## Final Windows package acceptance

The portable ZIP and NSIS installer were downloaded from the verified OSS mirror, and their local SHA-256 digests exactly match the GitHub Release assets:

- `markion_0.7.2_x64-portable.zip` — `ba22e21ecfde8b2e6e5bf37056d8093dbe92eda82ad6d1994ae89fe0569132b7`
- `markion_0.7.2_x64-setup.exe` — `86ff6db12acf344f9c108cf86917e886a6e38230eb64778880876c0800aeec1b`
- Extracted portable v0.7.2 executable — `7f1982fe3c42b78f2ca1ed58276284f8cbc538f80ff335bbeb67e5126cc5cd02`. All 225 packaged assets match the checkout after accounting for Windows CRLF in 143 Markdown and 18 SVG files; the other 64 are byte-identical. The pinned MarkNice bundle passed verification, with manifest SHA-256 `e45d0d19db043a43f05e02a5a7577211cc2e5fa3e977a90d2b1349806d156f42`.

The final portable app reported `0.7.2` and opened a visible native window titled `Markion - markion-final-portable-qa.md` with an isolated profile. Its test document remained byte-identical at SHA-256 `45fcb9228ce497e0041567d1cc66231125474f949be074356d32005373d4a94c`, and the app closed normally. The separate packaged callback replay passed with nine observations, version `0.7.2` and report SHA-256 `d1f526b6890ccb553205ea28347d40d0794f55d2af09f30f070100069d446f7a`. This replay covers native GPUI windows, paint and application input callbacks, not OS keyboard, mouse or IME injection. Clean NSIS installation and real-input variants remain within V072-EX-01.

## Tagged workflow and public verification

- Annotated tag `v0.7.2` (tag object `af8a668d56e6fb53e547acda33c38861aa4aaa46`) points to dedicated release commit `2599aceead1e40386f2411748885aaca0bffb657`. The [tag workflow](https://github.com/willmove/markion/actions/runs/47069000370) ran on that exact commit. All 11 jobs passed on attempt 1, including the shared quality gate, four native package jobs, AppImage launch, both macOS installed-app launches, updater signing, GitHub publication and OSS mirroring. The [main quality run](https://github.com/willmove/markion/actions/runs/47069000115) and [main packaging run](https://github.com/willmove/markion/actions/runs/47069000381) also passed.
- Both macOS DMGs and their mounted apps passed Developer ID, Gatekeeper and stapled notarization checks. Both installed apps opened visible windows on matching native runners. The public Apple Silicon DMG SHA-256 `c345da7f57a2e0893bf0b19969961ac67ef45e34673d9bfe58f293452b473ece` and Intel DMG SHA-256 `c121af7900c36476daace7348882c8df5edfc3d35ddb9238d5eb77143dd761a2` exactly match the native smoke-job evidence.
- [Markion v0.7.2](https://github.com/willmove/markion/releases/tag/v0.7.2) was published at `2026-12-03T09:08:53Z` as the latest stable, non-draft release. Curated bilingual notes, the full comparison and 18 assets are present.
- Public verification checked all 18 GitHub assets, all seven GitHub/OSS updater signatures, both updater manifests, and 21 public OSS objects. The manifests report `0.7.2` with four `platforms` and three `system_packages` entries on their respective hosts. Every signature matches its manifest entry, every OSS object returned HTTP 200, and all ten GitHub/OSS package SHA-256 digests match. Evidence is retained in `target/tmp/release-v0.7.2/public-release-verification.json`.
- Manual cases covered by V072-EX-01 remain unrun and are not claimed as passes. Results above cover only the exercised variants.
