## Context

The current background SVG converter reuses candidate character maps. Once a face is selected, the converter still calls into the font database for shaping and for individual glyph outlines.

## Decisions

- Select faces against the original font catalog. Lazily register a memory-backed copy of each selected face in a render-local database with the same metadata and collection index. Share the copied data by source file, and exclude previously used faces by their returned IDs.
- Keep the updated font database additive so nested SVG conversions can use the same face IDs. The byte budget bounds copied data to 32 MiB per render. A file above the remaining budget keeps its original backing.
- Compare the same three report fences through the existing 2× raster pipeline, including exact pixel comparisons. The complete raster cache and document-derived state retain their existing ownership.

## Verification

Five fresh Windows processes per variant ran the same report fences through the existing Mermaid backend and generated 2× BGRA rasters. The prior renderer in this comparison already includes character-map caching and the reduced routing budget.

| Fence line | Prior median | Updated median | SVG conversion before and after |
| --- | ---: | ---: | ---: |
| 18 | 1,092 ms | 820 ms | 342 ms → 74 ms |
| 145 | 250 ms | 110 ms | 166 ms → 28 ms |
| 287 | 188 ms | 106 ms | 111 ms → 28 ms |

All three sanitized SVGs and rasters matched the prior versions byte for byte. The first diagram's backend stage still accounted for about 695 ms.
