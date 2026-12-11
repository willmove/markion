## Context

Local Cargo commands use the developer's selected compiler. The quality and native build workflows install the moving `stable` channel independently. See the [proposal](proposal.md) for the build failure this creates.

## Decisions

- Pin the stable Rust 1.100.1 patch release in `rust-toolchain.toml`. Rustup selects it for normal Cargo commands in the checkout and provisions `rustfmt` and `clippy` for the existing quality script. This also gives CI a single source for the version.
- Set `package.rust-version` on the Markion application to the verified compiler version. Cargo uses that metadata when a user explicitly selects an older compiler. The requirement belongs to the application because it owns the GPUI dependency.
- Invoke `rustup toolchain install` from the checkout in the quality and native build jobs. Keep the release matrix's target as a per-job argument so the ARM Mac runner also installs the Intel Rust standard library for its cross build.
- Enable GPUI test parking before the table and untitled-document image insertions start. Their Tokio tasks can wake the GPUI scheduler before the waiting helper is called. This follows the existing setup for the clipboard and file image tests and preserves the document and undo assertions.

## Migration Plan

Contributors keep their platform-native build tools and run Cargo from the repository root with Rustup. The first invocation can install the pinned version and components. An explicit toolchain override takes precedence over the repository file.
