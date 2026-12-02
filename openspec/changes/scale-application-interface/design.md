## Context

Markion mixes pixel-sized controls and GPUI spacing units. The GPUI window already converts between logical layout and physical display pixels.

## Goals / Non-Goals

Scale the entire application surface using the existing layout and painting pipeline. Document typography settings and export rendering continue to use their configured units.

## Decisions

- Apply window content zoom together with OS scale for painting and invert only the content zoom for available layout size and coordinates delivered by the platform. Convert IME geometry back in the other direction.
- Keep the platform's outer window bounds and resize API in OS coordinates. Convert client-decoration insets at the boundary and reserve the native macOS title bar height.
- Persist bounded presets in General preferences. Limit overlay height to the available layout viewport, so scrolling and the zoom control stay usable in a small window.

## Risks / Trade-offs

Coordinate differences can misalign input or native decorations. Keep conversions at the window and platform input boundary and exercise pointer hit testing at non-default zoom.

## Migration Plan

Older preferences use 100% automatically.
