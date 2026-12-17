## Why

Ready images can survive the final claim and capacity eviction discards handles needed for GPUI cleanup. First distinguish raster ownership from allocator and renderer overhead.

## What Changes

Promptly evict large decoded resources after the last claimant leaves, preserve small-image reuse and deliver evictions to GPUI.

Non-goals include changing release packaging, persistence, sync or Markdown semantics. Preserve versioned caches, immutable snapshots and late-result checks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `preview-image-memory` — Release large unclaimed raster resources.

## Impact

Root application, deterministic regression tests and measurement records. No new workspace dependencies.
