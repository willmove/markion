# Design

## Context

See `proposal.md` for motivation. On Linux hosts without Windows core fonts (`Trebuchet MS`, `Verdana`, `Arial`), `mermaid-rs-renderer`'s default CSS font stack resolves to `DejaVu Sans`, which has wider Latin glyph advances. The first Mermaid flowchart in `ai_video_industry_report_2026-V1.md` therefore lays out to `1716.98 × 1222.4` SVG units on Linux (vs. slightly narrower on Windows).

In `src/app/diagram.rs`, the background render pipeline flows as:

```text
schedule_diagram_renders (captures max_completed_bytes)
        |
        v (background executor)
DiagramRegistry::render -> sanitized SVG + intrinsic size
        |
        v
rasterize_diagram(render, max_raster_bytes)
        |-- usvg::Tree::from_data (system fontdb + per-render font cache)
        |-- diagram_raster_geometry(tree.size(), max_raster_bytes) -> (width, height, scale)
        |-- resvg::render at uniform scale -> premultiplied RGBA -> BGRA RenderImage
        |
        v (UI thread)
DiagramCache::complete -> Ready(RenderImage, intrinsic presentation size) | NeedsSpace | Error
```

Previously, `rasterize_diagram` unconditionally multiplied both SVG axes by `DIAGRAM_SUPERSAMPLE` (`2.0`), allocating a `3434 × 2445 × 4 = 33,584,520`-byte (`32.03 MiB`) bitmap that `DiagramCache::complete` immediately discarded because it exceeded `DIAGRAM_CACHE_MAX_BYTES` (`33,554,432` bytes / `32.00 MiB`). Presentation in `InlineDiagram` and `diagram_zoom_view` already sizes exclusively from the sanitized intrinsic size rather than the raster's pixel count.

## Goals / Non-Goals

**Goals:**
- Fit every valid diagram raster within `max_completed_bytes` and `DIAGRAM_MAX_RASTER_EDGE` (`8192` px) before allocating a `Pixmap`, keeping full `2.0×` supersampling whenever it fits.
- Keep presentation size and aspect ratio identical to the sanitized SVG's intrinsic dimensions in Split Preview, Read mode, Visual Edit, and the enlargement dialog.
- Preserve `DiagramCache`'s 32 MiB byte bound, visible-entry protection, eviction rules, and rejection of oversized prebuilt rasters.
- Log structured warnings via `tracing::warn!` on diagram render/raster/admission failure without logging document source text.

**Non-Goals:**
- Changing `DIAGRAM_CACHE_MAX_BYTES`, `DIAGRAM_SUPERSAMPLE`, or `DiagramCache`'s eviction policy.
- Overriding `mermaid-rs-renderer`'s font stack or bypassing system text metrics (which would misalign box widths against the fonts `usvg` actually draws).
- Touching `crates/diagram`, Markdown parsing, document versioning, or HTML export.

## Decisions

### Clamp raster scale uniformly in `rasterize_diagram` before allocating the pixmap
Compute `(width, height, scale)` in a pure helper `diagram_raster_geometry(tree_size, max_raster_bytes)`:
1. Reject non-finite or non-positive SVG dimensions, or a byte budget below 4 bytes (`max_pixels == 0`).
2. Fast path: if `ceil(w * 2.0)` and `ceil(h * 2.0)` each fit within `DIAGRAM_MAX_RASTER_EDGE` (`8192`) and their product is `<= max_pixels`, return `(ideal_w, ideal_h, 2.0)` unchanged.
3. Clamped path: bound `scale` by `min(2.0, max_edge / max(w, h), sqrt(max_pixels / (w * h)))`, floor dimensions into `[1, max_edge]`, shrink the longer axis if short-axis floor clamping pushed `width * height > max_pixels`, derive the exact uniform render scale `min(width / w, height / h, 2.0)` (stepping down one ULP if `f32` rounding exceeds `width` or `height`), and tighten integer dimensions to `ceil(dim * scale).min(dim)`.

Alternatives considered:
- *Raise `DIAGRAM_CACHE_MAX_BYTES` (e.g., to 64 MiB)*: Rejected as a standalone fix because it increases Markion's bounded memory footprint (contradicting the 32 MiB budget chosen in `stabilize-visual-diagram-rendering`) and still fails on any slightly larger diagram.
- *Force `fast_text_metrics = true` or override `mermaid-rs-renderer`'s font stack on Linux*: Rejected because `usvg` still renders the SVG with installed system fonts (`DejaVu Sans` on Linux), so mismatching measurement fonts would cause node text to clip or overflow node boxes, and it would not fix legitimately large diagrams on any OS.

### Pass `self.diagram_cache.max_completed_bytes` when scheduling background renders
Read `self.diagram_cache.max_completed_bytes` in `schedule_diagram_renders` and pass it into `rasterize_diagram` on the background task. `DiagramCache::complete` retains its own `byte_len > self.max_completed_bytes` guard so cache invariants remain enforced even if `max_completed_bytes` changes or a caller supplies a prebuilt `RenderImage`.

### Add diagnostic `tracing::warn!` on failure paths
Emit structured `tracing::warn!` entries in `DiagramCache::complete` when a render fails, exceeds the budget, or is deferred with `NeedsSpace`, logging only `backend_id`, error kind/detail, and byte counts (never authored diagram source).

## Risks / Trade-offs

- [Very large diagrams rasterized below 2× appear slightly softer when zoomed to 1:1 on HiDPI displays] → For diagrams just above 32 MiB (such as the reported Linux diagram at `1716.98 × 1222.4`), the clamped scale is ~`1.9985×`, visually indistinguishable from `2.0×`. Even much larger diagrams remain crisp when fitted to the document column and are far better served than failing to render at all.
- [A single ~32 MiB diagram leaves minimal headroom for a second simultaneously visible diagram in the same viewport] → Preserves the existing `NeedsSpace` spec contract and 32 MiB memory ceiling; normal scrolling evicts offscreen entries cleanly.

## Verification

On Linux (`UOS Desktop 25`, where `mermaid-rs-renderer`'s CSS font stack resolves to `DejaVu Sans`):
- Before the fix, the first Mermaid flowchart in `ai_video_industry_report_2026-V1.md` laid out to `1716.98 × 1222.4` SVG units, rasterized at fixed `2.0×` to `3434 × 2445` (`33,584,520` bytes / `32.03 MiB`), and was rejected by `DiagramCache::complete` (`32.00 MiB` bound).
- With `diagram_raster_geometry`, that same intrinsic geometry clamps uniformly to `scale ≈ 1.9985×` (`3432 × 2443` / `33,537,504` bytes / `31.98 MiB`), fits inside `DIAGRAM_CACHE_MAX_BYTES`, and presents at its exact intrinsic size. Smaller diagrams (`4735 × 923` and `5291 × 357`) remain unchanged on the `2.0×` fast path.
- Unit and GPUI tests cover normal `2×` supersampling, byte-budget clamping, `8192`-pixel edge clamping, intrinsic presentation size preservation, end-to-end Visual Edit rendering under a tight cache budget, and a dense multi-subgraph Mermaid flowchart exceeding `32 MiB` at `2×` in both Light and Dark themes.
