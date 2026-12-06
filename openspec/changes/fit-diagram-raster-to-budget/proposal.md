# Proposal

## Why

Large Mermaid diagrams that render cleanly on Windows can fail with "Diagram rendering failed" on Linux because wider fallback fonts (`DejaVu Sans` vs. `Trebuchet MS`) produce slightly larger SVG intrinsic dimensions, pushing the fixed 2× supersampled raster just past the 32 MiB `DiagramCache` byte limit (for example, `1716.98 × 1222.4` SVG units becomes `3434 × 2445 × 4 = 32.03 MiB`, exceeding the `32.00 MiB` bound by ~30 KiB and getting rejected). Any sufficiently large diagram also risks exceeding the cache byte bound or GPU texture edge limits when rasterized at a fixed 2× factor regardless of OS.

## What Changes

- Bound diagram rasterization scale in the application rasterizer so each diagram uses up to `DIAGRAM_SUPERSAMPLE` (`2.0`) when that fits within the configured raster byte budget and a maximum texture edge cap (`8192` px), and uniformly reduces the raster scale to fit inside both bounds when a 2× raster would exceed them.
- Preserve the sanitized SVG intrinsic dimensions as the presentation size (and aspect ratio) in Visual Edit, Split Preview, Read mode, and the enlargement dialog even when the raster scale is clamped below 2×.
- Emit a structured `tracing::warn!` diagnostic (without diagram source content) whenever diagram rendering, rasterization, or cache admission fails so render failures are observable in application logs.
- Keep `DiagramCache`'s hard memory bound (`DIAGRAM_CACHE_MAX_BYTES = 32 MiB`) and rejection of oversized prebuilt rasters unchanged.

Non-goals: raising `DIAGRAM_CACHE_MAX_BYTES`, altering `mermaid-rs-renderer`'s font stack or layout metrics, modifying HTML export, or adding new user-facing localized strings.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `diagram-rendering`: Allow large diagrams whose 2× supersampled raster would exceed the configured raster byte budget or maximum raster edge to rasterize at the highest uniform scale that fits within those bounds while still presenting at their sanitized intrinsic size and aspect ratio.

## Impact

- Application diagram rasterizer and background render scheduling in `src/app/diagram.rs` (plus regression tests covering budget-clamped scaling, edge clamping, intrinsic presentation size, and the reported complex flowchart).
- Preserves all project invariants: `crates/diagram` remains GPUI-free; derived Markdown state stays cached per version; diagram rendering and rasterization remain asynchronous off the GPUI frame path and cannot mutate document state.
