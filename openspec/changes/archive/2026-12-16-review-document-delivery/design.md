## Context

Writers currently choose a filename without knowing which parts of a draft can survive conversion. A late failure can leave an incomplete destination.

## Goals / Non-Goals

Explain saved or dirty snapshot state, backend, page settings, document structure and resource risks before conversion. Keep the source format and persistence policy.

## Decisions

Use an explicit, immutable document and settings snapshot for the review and the writer. Scan source events only on request and use the existing image resolver. Never fetch a URL just to assess a document. Use source byte offsets only for a matching instance and version. A native review prompt lists findings with line numbers and allows cycling and locating them. Make a failed attempt recoverable and publish completed bytes by atomic replacement under existing write admission.

## Risks / Trade-offs

Warnings cannot predict exact pagination or font availability. Label heuristics and preserve fallback reporting. Never risk the source when a path resolves back to it.

## Migration Plan

No profile migration or changes to stored documents. Revert this isolated change to return to previous behavior.
