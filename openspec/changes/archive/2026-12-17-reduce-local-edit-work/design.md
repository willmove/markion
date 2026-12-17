## Context

Earlier measurements showed position-dependent tails on mixed 1 MiB documents. Current derivation repeatedly scans source context and relocates visual ranges.

## Goals / Non-Goals

Profile a fixed UTF-8 edit trace and eliminate measured duplicate work while preserving global-context fallback and canonical identities.

Keep the canonical Markdown source and existing editor and export contracts. No absolute timing gates or release changes.

## Decisions

Use the existing source-mapped cache for facts proven for a specific version. Reuse immutable derivation when the input context permits. Compare localized updates to a fresh full derivation for changed syntax and byte shifts. Keep a single source of parser truth.

## Risks / Trade-offs

Global context and offsets can change on any edit. Invalidate facts with their owner, keep source/version checks and never publish an older version. Preserve correctness even where elapsed times are noisy.

## Migration Plan

No migration. Each change can be reverted without touching user files.
