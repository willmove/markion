## Context

Historical measurements mix model and desktop boundaries. The integrated editor needs comparable samples for first input, writing, and idle retention.

## Goals / Non-Goals

Add reproducible isolated workloads for startup, large documents, idle tabs and resource teardown. Keep the source format and persistence policy.

## Decisions

Compare optimized builds on the same host with fixed synthetic inputs. Separate process launch, callback-to-paint, file discovery, process reuse, command-time scanning and model timings. Collect process counters without document content or personal profiles. Keep instrumentation optional and preserve versioned derived caches, text handles and highlighting.

## Risks / Trade-offs

Timing is host dependent. Missing sensors, display presentation, unsupported platforms and unverified cold caches must be explicit. No hard performance threshold.

## Migration Plan

No profile migration or changes to stored documents. Revert this isolated change to return to previous behavior.
