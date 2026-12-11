## 1. Toolchain and CI

- [x] 1.1 Pin the stable compiler and quality components, declare the application minimum in Cargo, and update source-build instructions. Check `rustup show active-toolchain` and the diagnostic when invoking Cargo with Rust 1.98.1.
- [x] 1.2 Install the repository toolchain in the quality and native build jobs. Validate the workflow YAML and exercise the setup commands for the available targets.

## 2. Verification

- [x] 2.1 Configure the two failing image insertion tests to accept completion from the shared Tokio runtime. Re-run both cases in the parallel workspace suite.
- [x] 2.2 Run `cargo build` and `cargo test --workspace --locked` on Windows with the repository-selected toolchain. Validate the OpenSpec change and record verification results.

## Verification

- On Windows x86_64 MSVC, Rust 1.98.1 reproduced `E0658` before the change. After the change, explicitly selecting 1.98.1 produced Cargo's minimum-version diagnostic. Ordinary `cargo build` selected Rust 1.100.1 and passed. `gpui-macros` also compiled in an empty target directory.
- The Windows workspace suite passed 2,547 tests with five marked ignored and zero failures. Both image insertion tests passed in the parallel run after enabling test parking before their Tokio operations.
- The Windows quality gate passed formatting, Clippy, a second full workspace test run, MarkNice bundle verification, and strict OpenSpec validation. Both workflows parsed and retained the four native build targets. The Rustup setup commands selected the pinned toolchain on Windows and Ubuntu under WSL, and verified both macOS target standard libraries from Windows. The GitHub-hosted build jobs remain unverified.
