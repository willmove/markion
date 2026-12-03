## Context

The converter returns Markdown chunks, validated raster assets, and diagnostics. The native report currently passes those chunks to a create-only publisher and reopens the resulting file. The existing drop handler already routes text files and images from editor and preview panes.

## Goals / Non-Goals

Use the current converter, report, and unsaved-tab lifecycle for both entry points. Keep the draft editable with the normal Markdown rendering and recovery paths. Word conversion semantics and the browser session remain outside this change.

## Decisions

- A single background conversion and report sequence handles the file picker and a batch of dropped files. Await each report before opening the next. The generation guard continues to reject canceled or superseded work.
- Render validated embedded raster assets as data URLs while preparing the draft on the worker. This lets normal editing, preview, recovery, and saving retain images together with the document text.
- Use the existing draft tab lifecycle to instantiate dirty, pathless Markdown and schedule its first recovery snapshot. Store the source stem as tab presentation metadata. Draft creation goes through the normal per-version caches.

## Risks / Trade-offs

Inline image data increases Markdown size. Check the expanded output against the converter's Markdown byte limit and retain the managed save workflow when the draft cannot fit. Keep the report's deliberate confirmation for content-loss results.

## Migration Plan

Open new Word imports through the new flow. Existing Markdown and asset folders require no migration.
