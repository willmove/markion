## ADDED Requirements

### Requirement: Shared Rust toolchain for application builds
The repository SHALL declare one stable Rust toolchain compatible with its locked application dependencies and provision the components used by the local quality gate. The application manifest SHALL declare its minimum supported Rust version. The quality and native build jobs SHALL use the repository's toolchain, and each native build job SHALL provision the matrix target it builds.

#### Scenario: A contributor has an older global default compiler
- **WHEN** a contributor runs `cargo build` through Rustup from the checkout with no explicit compiler override
- **THEN** Rustup selects the repository's compatible stable compiler

#### Scenario: A contributor explicitly selects an unsupported compiler
- **WHEN** a contributor builds the application with a compiler older than the declared minimum and Cargo can read the manifest
- **THEN** Cargo reports the minimum version before compiling the application dependencies

#### Scenario: CI prepares a native or cross-target build
- **WHEN** a quality or native build job installs Rust from the checkout
- **THEN** it selects the compiler declared by the repository
- **AND** a native build job installs the standard library for its matrix target
