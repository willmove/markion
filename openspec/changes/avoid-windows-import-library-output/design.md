## Context

The Windows binary contains exported symbols from the statically linked Oniguruma library. Microsoft's linker can generate an import library and an export object for that binary. The host Rust compiler reports localized progress for those files under its linker warnings lint.

## Decisions

- Pass `/NOIMPLIB` and `/NOEXP` to final link targets of the root package when Cargo reports the Windows MSVC ABI. A local linker probe confirmed the options omit both sidecars and keep the PE export table.
- Verify the normal Cargo build with the installed localized linker and compare the executable's export names. Cargo still forwards diagnostics from the linker.

## Verification

`cargo build --locked` succeeded with the Chinese-language MSVC linker. The import library and export object timestamps were unchanged, and the executable retained all 163 PE exports and its version resource.
