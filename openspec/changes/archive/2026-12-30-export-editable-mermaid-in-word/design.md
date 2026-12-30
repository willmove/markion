## Context

The Word writer currently rasterizes a registry result. The existing Mermaid renderer computes node bounds, labels, endpoints and sequence-specific layout before producing SVG. The current portable ZIP and Linux DEB can be compressed more tightly at build time.

## Goals / Non-Goals

Make common diagrams directly editable in desktop Word while preserving fidelity for readers without drawing support. Preserve the normal release optimization profile, installed features and preview behavior. Edited shapes do not regenerate Mermaid source.

## Decisions

- Use the existing parsed fence and obtain a bounded layout and sanitized SVG from the same render on export only. Deriving connections by tracing SVG pixels would lose semantic endpoints. Keep preview data and document versions untouched.
- Use a Word drawing canvas for shapes with editable text and connectors. Use markup compatibility to select the native canvas or a single picture referencing SVG and PNG. Reuse existing page fitting, captions and orientation. Limit native complexity and use the picture when a mapping would lose important content.
- Use standard lossless compression for distribution archives. Report download bytes separately from the raw executable. Avoid startup unpackers, dependency removal and slower on-demand compression for mounted application images.

## Risks / Trade-offs

- Word text metrics and routing vary. Check a real Word open, edit, save and reopen cycle and inspect rendered pages alongside XML assertions.
- Old readers can select different fallbacks. Verify both media relationships, their content types and dimensions.
- Native sizes vary by platform. Compare the local Windows package with its baseline and report remaining platform checks in CI.
