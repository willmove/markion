## Context

The Windows dialog maps all affirmative buttons to IDOK and chooses the first match. The browser article parser treats YAML as headings and a named footnote as a reference link before the Word writer sees it.

## Goals / Non-Goals

Isolate dialog actions and retain source semantics through Word serialization. Keep other platform dialogs and the offline resource boundary intact.

## Decisions

- Use distinct GPUI button roles in Markion and check the initiating tab before dispatch. Changing the vendored platform for every application prompt would broaden the fix unnecessarily.
- Prepare the Word article from the captured Markdown through the existing themed sanitizer. Detect closed front matter before parsing and tokenize notes before ordinary link parsing. Post-processing heading text cannot reconstruct consumed definitions.
- Connect validated note references to a Word footnotes part via internal relationships. Escape note text through the writer. Never insert authored XML. Run this work on demand at export time, outside all document version caches and the typing path.

## Risks / Trade-offs

Protect literal syntax in code and ordinary thematic rules with negative tests. Exercise the Word package with and without notes and verify an actual Word viewer. Recheck the initial failure in the signed rehearsal artifacts separately after pushing the source.

## Migration Plan

No persisted format migration. Ship the rebuilt desktop and bundled workspace together. Reverting this change would reintroduce the data loss risk.
