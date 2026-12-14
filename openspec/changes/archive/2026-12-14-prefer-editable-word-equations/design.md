## Context

The desktop exporter receives cached blocks. MarkNice captures a themed HTML snapshot and imports it into Word as an HTML chunk. The chunk cannot directly populate native Office Math in document.xml.

## Goals / Non-Goals

Preserve editable notation, document order and the existing offline trust boundary. Avoid new preview work, external conversion tools and changes to non-Word formats.

## Decisions

- Desktop flow uses cached math payloads → RaTeX syntax tree and symbol table → Office Math. This handles nested arguments, environments and expanded commands. Retain local image and source fallbacks.
- Browser flow uses the captured article → local MathJax math tree → Office Math → a JSZip DOCX with native paragraphs, runs, tables, links and drawings. Keep the existing HTML package route for articles without native math. Map theme styles from the sanitized Word presentation, keep user data out of XML markup and use internal equation references only during conversion.
- Both writers map structures recursively, including delimited arrays, cases, multiline equations, accents, limits, styled alphabets and nested scripts. An unsupported structure rejects only its formula. The browser rasterizes only failed conversions. No new typing path or version cache.

## Risks / Trade-offs

- Word supports a subset of browser layout. Verify mixed content and representative styles in real readers.
- A valid package can still flatten math. Inspect Office Math structures, media counts, visible output and editability.
- Keep runtime dependencies pinned. Validate the bundle and its offline browser self-test.

## Migration Plan

Ship the checked-in resources together. No user configuration changes.
