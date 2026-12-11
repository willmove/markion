## Why

The Windows workspace suite has intermittently timed out while spawning a successful formatter fixture. The hosted candidate quality gate also timed out while running the installed `rustfmt`.

## What Changes

- Give formatter integration tests a bounded startup budget for hosts that run the workspace suite in parallel.
- Keep the short deadline in the intentionally hanging fixture so it still exercises timeout handling.

## Capabilities

### New Capabilities

### Modified Capabilities

## Impact

Test configuration in `src/code_format.rs`. The application formatter still uses the existing command timeout and editing pipeline.
