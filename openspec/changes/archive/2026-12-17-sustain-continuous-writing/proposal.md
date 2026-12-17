## Why

The phase-six window improved isolated input. End-of-document typing still shows long tails, saving a 1 MiB draft took longer, and neither burst delivery nor scrolling into a relocated suffix was measured. Switching Quick Open scope while keeping a query requires a pointer or editing the prefix.

## What Changes

- Trace rapid typing, visible updates, queue depth, scrolling and explicit saves on disposable native sessions. Compare matched controls, fresh defaults, idle tabs and image retention.
- Reduce avoidable work in the measured writing path, preserve per-version sharing, stale checks, atomic publication and recovery.
- Give Quick Open a local keyboard path to each scope, visible shortcuts and composition protection.

Non-goals include changes to Markdown semantics, editing defaults, weaker durability, user data migration and release packaging.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `engineering-quality` covers sustained native input and avoiding repeated work.
- `reliable-file-persistence` covers durable writes with existing permissions.
- `chrome-platform` covers keyboard access to Quick Open scopes.

## Impact

Root Rust app, shared atomic writer, tests, native measurement tooling and acceptance material. No workspace dependencies or file format changes.
