## 1. Formatter integration tests

- [x] 1.1 Use bounded test-only options for formatter subprocesses expected to finish normally. Verify the real rustfmt and path-with-spaces tests pass, including the explicit hanging-process assertion.
- [x] 1.2 Run the workspace quality gate and strict OpenSpec validation.

The eight formatter tests passed, including the real `rustfmt` and explicit hanging fixture. The Windows quality gate passed 2,547 workspace tests with five ignored, along with Rust formatting, Clippy, the MarkNice bundle verifier, and strict OpenSpec validation.
