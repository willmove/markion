# Proposal

## Why

Advancing one byte prevents a stall on a truncated tag, but repeated less-than signs can still rescan the remaining input quadratically. Repeated unclosed raw-text tags have the same risk.

## What Changes

- Bound repeated lookahead in shared HTML fragment and table scanning while preserving literal fallback.
- Measure scanned bytes with deterministic regression tests.

Non-goals include changing the supported HTML dialect or adding general document size limits.

## Capabilities

### Modified Capabilities
- `markdown-editing` — bound malformed tag scanning in HTML preview decomposition.

## Impact

HTML scanners and test-only work counters. No changes to persisted data, dependencies or per-version Markdown caching.
