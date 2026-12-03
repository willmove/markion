# Markion v0.7.2 release verification

**Status: Automated preflight passed; tagged workflow and final package verification pending.**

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

## Tagged workflow and public verification

Pending.
