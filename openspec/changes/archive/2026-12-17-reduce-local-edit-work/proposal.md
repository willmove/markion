## Why

Earlier measurements showed position-dependent tails on mixed 1 MiB documents. Current derivation repeatedly scans source context and relocates visual ranges.

## What Changes

Profile a fixed UTF-8 edit trace and eliminate measured duplicate work while preserving global-context fallback and canonical identities.

Non-goals include changing release packaging, persistence, sync or Markdown semantics. Preserve versioned caches, immutable snapshots and late-result checks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `engineering-quality` — Reduce repeated work during local edits.

## Impact

Root application, deterministic regression tests and measurement records. No new workspace dependencies.
