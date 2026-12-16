## Context

A browser preview can outlive the original draft. The author needs to know which revision it represents and which images require manual handling.

## Goals / Non-Goals

Present capture time, unsaved state and session-only editing boundaries before handoff and in the browser. Keep the source format and persistence policy.

## Decisions

Reuse the explicit review and snapshot pipeline. Pass only presentation metadata through the existing authorized session response. The native review can locate image occurrences. Browser content stays session-local. Preserve the existing managed-resource allowlist, clipboard confirmation and capability isolation, and update the bundled asset manifest.

## Risks / Trade-offs

Browser edits can change offsets, so navigation to native source stays native. No new browser-to-app mutation endpoint, external publishing or automatic upload.

## Migration Plan

No profile migration or changes to stored documents. Revert this isolated change to return to previous behavior.
