## Context

GPUI 0.3 clears opaque Windows render targets to white. It also collects multiple native clipboard representations. Wayland exposes blur availability separately from protocol binding.

## Goals / Non-Goals

Keep the existing layout, native captions, theme alpha and editor mutation path. Avoid global renderer changes and new preferences.

## Decisions

- Compact setting changes request Desktop Acrylic from the Windows adapter. On success the adapter records a non-opaque appearance for D3D11. On disable or failure it uses the opaque state. Calling the generic accent API as well could replace the DWM effect.
- Share Wayland capability events with windows and refresh on transitions. Reuse the existing client radii and apply zoom once. Avoid repeated X11 property queries.
- Select the clipboard representation in the app so the requested command, focused field and table semantics are available. Keep single-image import. Route text through existing undo and versioned document updates.
- Add stable accessibility identities and labels on the existing focus owners. This keeps keyboard routing and the per-version Markdown caches unchanged.

## Risks / Trade-offs

- Mock windows cannot test desktop composition. Check native rendering, including alpha and the effect of contrasting backgrounds.
- Some test compositors lack blur. Record the tested protocols and separate fallback checks from active effect verification.

## Migration Plan

Ship the app and adapter changes together. No preference migration is required.
