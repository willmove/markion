## 1. Preferences and launch selection

- [x] 1.1 Persist the startup mode and optional path and verify round-tripping, legacy defaults, and malformed fields with config tests.
- [x] 1.2 Apply the effective startup choice while retaining CLI precedence and existing session and recovery behavior. Verify launch choices and unavailable paths with GPUI tests.

## 2. Preferences interface

- [x] 2.1 Add localized mode controls and native path pickers to General preferences. Verify that valid picks save the choice, cancellation preserves it, and Reset Preferences restores the default.
- [x] 2.2 Run the workspace test suite, format and diff checks, and strict OpenSpec validation.
