## Context

Ready images can survive the final claim and capacity eviction discards handles needed for GPUI cleanup. First distinguish raster ownership from allocator and renderer overhead.

## Goals / Non-Goals

Promptly evict large decoded resources after the last claimant leaves, preserve small-image reuse and deliver evictions to GPUI.

Keep the canonical Markdown source and existing editor and export contracts. No absolute timing gates or release changes.

## Decisions

Cache reservation, decode completion and claim release pass displaced render handles to the UI thread. Drop neither shared rasters nor active decodes. Retain the existing decode limits, user-visible image quality and document version checks. Choose the large-raster threshold from measured fixture sizes and the cache budget.

## Risks / Trade-offs

Rapid switches may decode an unclaimed image again. Measure both peak and residual footprint. Correctness tests assert ownership and resource identity, independent of RSS.

## Migration Plan

No migration. Each change can be reverted without touching user files.
