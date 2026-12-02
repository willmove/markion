## Context

Three charts in a Windows report reproduced the slow uncached path. The first chart took about 2.6 seconds to produce its raster, including about 1.15 seconds of Mermaid layout and 1.07 seconds of SVG glyph fallback. Most of the layout time was spent selecting edge ports and routing edges through the same obstacle grid. In SVG conversion, the default fallback resolver can open and map the same font files for each distinct missing glyph. The raster pixel fill and channel conversion took about 56 milliseconds. The panning change affects the dialog when it is open. The background render pipeline is the same on both sides of that change.

## Decisions

- Bound the grid routing budget through the Mermaid backend's existing layout options. The renderer uses the budget to cap grid area and search steps, and already has an obstacle-aware alternate router. Preview and HTML export share this backend and its sanitized output. Check that the route change retains the nodes, groups, markers and authored labels on complex flowcharts.
- Cache each candidate face's Unicode character map for the duration of SVG conversion. The resolver follows the default style, order and exclusion rules, then checks the cached map for glyph coverage. Limit both the copied bytes and face count. Once the limit is reached, probe additional faces directly. This keeps memory tied to each render, including when diagrams are rendered concurrently.
- Keep SVG conversion and resvg work on the background executor. The diagram cache continues to reuse each completed raster by source, backend and theme. Benchmark cold misses from the same report in fresh processes and verify the zoom and document invariants in GPUI tests.

## Risks and trade-offs

An earlier transition to the alternate router can change individual paths through a dense diagram. Compare the report's before and after output and cover a complex flowchart in the backend tests. The routing budget applies to the shared renderer, so preview and export show the same paths.

## Verification

On Windows, five fresh processes per variant rendered the three parsed fences from `ai_video_industry_report_2026.md`. The harness alternated the baseline and updated variants, used the app's light theme and optimized development dependencies, and measured the CPU path from fence body through sanitized SVG to a 2× BGRA raster. The first fence includes process-local font initialization.

| Fence line | Baseline median | Updated median | Speedup |
| --- | ---: | ---: | ---: |
| 18 | 2,621 ms | 1,082 ms | 2.4× |
| 145 | 1,028 ms | 248 ms | 4.1× |
| 287 | 637 ms | 189 ms | 3.4× |

For the first diagram, the backend stage went from 1,126 ms to 680 ms and the SVG conversion stage from 1,442 ms to 345 ms. The raster still fits the existing 32 MiB cache budget. The resolver alone produced identical pixels for all three diagrams. With both changes enabled, the first diagram retained its 66 text spans, 35 edge paths and 35 arrowheads with revised routing. The other two diagrams produced identical sanitized SVG and pixels.
