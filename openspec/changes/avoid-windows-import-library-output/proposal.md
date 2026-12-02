## Why

The localized MSVC linker prints a progress message when the executable's static dependency exports cause it to generate import and export sidecars. Rust 1.98.1 presents the Chinese message as a warning.

## What Changes

- Omit the unused import library and export object when linking the Markion executable and its test targets with MSVC-compatible tools.
- Check successful builds and preservation of the executable's exports.

## Capabilities

### New Capabilities

### Modified Capabilities

- `engineering-quality` keeps the normal Windows build output focused on actionable diagnostics.

## Impact

The root build script applies the options to Windows MSVC targets. Windows resources and executable exports continue to use the existing link path.
