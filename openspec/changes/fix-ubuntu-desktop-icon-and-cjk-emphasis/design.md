## Context

Cargo-packager 0.11.8 derives the desktop entry filename and icon basename from the main executable in both its DEB and AppImage builders. The RPM and pacman builders inherit the DEB launcher. GPUI forwards `WindowOptions.app_id` to the Wayland compositor and writes it to `WM_CLASS` on X11.

The HTML renderer already sets the emphasis style. The Linux text backend shapes styled runs through cosmic-text 0.14.2, whose style filter can exclude upright CJK fallback faces before glyph coverage is checked. GPUI already supports synthetic italic rasterization after a fallback face is selected.

## Goals / Non-Goals

- Preserve existing launcher filenames and pins.
- Exercise the actual Linux shaping and rasterization path with Latin italic and upright Chinese fonts.
- AppImage host integration continues to use the desktop entry supplied by the package.

## Decisions

- Use the existing `markion.desktop` basename for the Linux window ID. A shared cargo-packager desktop template sets `StartupWMClass` along with the existing launcher fields. Package checks inspect the extracted launcher and icon.
- Use cosmic-text 0.19, which is already in the workspace dependency graph and ranks fallback candidates across styles. Feed the requested style into shaping. Carry the final glyph's face, weight and synthetic slant into GPUI's font and raster cache keys. The data still flows from the cached preview span to a GPUI font run and then to shaped glyphs. No per-version Markdown state changes.

## Risks / Trade-offs

- A shaping library upgrade can change font selection and metrics. Exercise mixed-script text, upright and styled raster variants, and the existing Linux font fallback checks.
- An AppImage needs a host desktop entry for desktop-shell matching. The bundled entry provides compatible metadata for integration tools that preserve its desktop ID.
