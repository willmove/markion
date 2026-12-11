## Why

After the GPUI 0.3.0 upgrade, `cargo build` on Rust 1.98.1 fails with `E0658` in `gpui-macros` because `str::trim_prefix` became stable in Rust 1.100.0. The checkout needs to select a compatible compiler for ordinary Cargo commands.

## What Changes

- Select Rust 1.100.1 and the quality gate components from the repository root.
- Declare the application’s minimum Rust version in Cargo so an explicit older compiler receives a version diagnostic.
- Use the same Rust selection in local development and CI while retaining the native release targets.
- Let the two affected image insertion tests receive completion from the shared Tokio runtime during workspace verification.

## Capabilities

### Modified Capabilities

- `engineering-quality` will require a shared, compatible Rust toolchain for local builds and CI.

## Impact

This affects the app manifest, toolchain setup, GitHub workflows, and source-build instructions. Non-goals include dependency upgrades and editor behavior changes.
