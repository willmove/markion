# Tasks

## 1. Adaptive Diagram Raster Scaling and Diagnostics

- [x] 1.1 Add `DIAGRAM_MAX_RASTER_EDGE` (`8_192`) and `diagram_raster_geometry` in `src/app/diagram.rs`, update `rasterize_diagram` and `schedule_diagram_renders` to pass `self.diagram_cache.max_completed_bytes`, and add unit tests covering normal 2× supersampling, byte-budget clamping (including a `1717×1223` SVG exceeding 32 MiB at 2×), max-edge clamping, intrinsic presentation size preservation, and tiny-budget failure; verify with `cargo test --bin markion app::diagram::tests`.
- [x] 1.2 Add structured `tracing::warn!` logging on diagram render/raster failure and cache budget rejection/deferral in `DiagramCache::complete` (without logging diagram source), and add a regression test rendering a complex multi-subgraph Mermaid flowchart matching the failing Linux geometry through the full registry + rasterizer + `DiagramCache` pipeline; verify with `cargo test --bin markion app::diagram::tests`.

## 2. Integration Verification

- [x] 2.1 Verify all diagram and GPUI integration tests plus workspace test suite and OpenSpec validation pass (`cargo test --workspace`, `openspec validate fit-diagram-raster-to-budget`).
