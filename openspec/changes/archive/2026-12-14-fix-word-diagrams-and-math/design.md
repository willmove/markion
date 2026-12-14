## Context

The desktop writer consumes cached blocks and rich spans. Word accepts native Office Math and DrawingML. The browser writer packages themed HTML in MHT, which cannot reliably display inline SVG equations. See proposal.md for the observed failures.

## Goals / Non-Goals

Keep both writers offline and preserve the browser snapshot boundary. Leave the native preview cache, file lifecycle, and import APIs alone.

## Decisions

- Cached blocks and spans feed the built-in writer. Use the registry's passive light SVG and the existing font-aware PNG path for diagrams. Try structured Office Math first, then render unsupported expressions through the native math renderer. Use sized image runs with source descriptions and retain source if rendering or embedding fails. This preserves editability where available. Prepare only transient input for the optional Pandoc path.
- Use a pinned local Mermaid distribution in the browser to handle edited diagrams without posting any browser text back to the application. Keep generated SVG isolated from the live article. Share marked extensions between the real page and its self-test. Keep MathJax SVG for preview.
- Resolve pending diagrams against the captured article before Word conversion. Rasterize formulas at bounded resolution with explicit logical dimensions so layout survives Word's image normalization. Retain the themed HTML pipeline and its sanitization.

## Risks / Trade-offs

- Browser and desktop Mermaid support can differ. Each failure leaves readable source and other blocks intact.
- Image equations lose editability. Preserve source and prefer structured equations on desktop.
- Late browser work could overwrite a newer edit. Scope completion to its own nodes and snapshot. Bound raster dimensions and embedded sizes.

## Migration Plan

Ship the workspace and its digest manifest together. No saved configuration or document migration is required.
