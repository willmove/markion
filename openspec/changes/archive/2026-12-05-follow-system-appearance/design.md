## Context

`MarkionApp::from_startup_state` loads the manual theme and builds the initial palette. `apply_theme_by_name` changes the active palette and font contributions, updates status, and writes preferences together. `current_preferences` currently serializes the active theme name. A system callback using that path directly would overwrite the user's manual theme and write the file on each appearance change.

## Goals / Non-Goals

- Keep effective theme resolution and rendering in the existing app lifecycle. [Behavior contract](specs/theme-preferences/spec.md)
- Keep scope to Markion's application theme. Independent code-block color configuration and custom theme authoring are outside this change.

## Decisions

1. **Keep the persisted manual selection independent from the effective theme.** Store `follow_system_appearance` as a separate boolean and preserve the meanings of `theme` and `custom_theme`. All preference writes serialize the manual selection, including writes triggered by unrelated controls. Existing builds can still read those keys. Preserving both selections also avoids reserving a special theme name that could collide with a custom theme.
2. **Use GPUI's window appearance at startup and throughout the window lifetime.** In the `src/app/bootstrap.rs` window construction path, resolve the initial appearance before the first frame when available. Keep a single `Context::observe_window_appearance` subscription using the existing window-lifetime subscription pattern in `src/app/layout.rs`. Map GPUI Light/VibrantLight to Paper and Dark/VibrantDark to Ink. GPUI already supplies native events on Windows and macOS and forwards XDG Desktop Portal settings on Linux X11 and Wayland. This keeps desktop integration in the platform layer and avoids adding background polling or another dependency. When the Linux portal replies asynchronously, the same observer applies its initial report.
3. **Separate applying a theme from saving a preference.** Share the existing runtime theme application for swatches, Cycle Theme, the follow-system switch, and platform events. Keep the active name, palette, and any compatibility fields read by rendering consistent with the resolved theme. Recompute effective font families and refresh measurements only when those families change, then notify the view. Ignore repeated appearance events that resolve to the current theme, and ignore platform changes in manual mode. Explicit user actions own persistence and status feedback. Localize the switch with `src/i18n.rs` and keep the swatch marker tied to the active palette.

```text
config.toml --> manual theme + follow-system choice ----+
                                                        +--> effective theme --> palette and fonts --> render
GPUI window appearance --> Paper / Ink when enabled ----+
```

The theme path keeps the document text handle and per-version preview, outline, and stats data intact. Color changes reuse existing syntax token caches. Theme-supplied font changes can invalidate presentation measurements through the existing typography path.

## Risks / Trade-offs

- Linux portal availability and timing vary by desktop. Use GPUI's Light default when the portal is absent or has no preference, and verify initial and live reports on both Linux backends with a working portal.
- A manual custom theme can contribute fonts or disappear from disk while follow-system mode is enabled. Restore the latest available definition when returning to manual mode and use the existing Paper fallback for missing themes. Verify that font reflow preserves editing and selection state.
- Runtime notifications differ by backend. Verify both directions on Windows and macOS as well as Linux instead of inferring native behavior from a simulated theme-setting test.

## Migration Plan

The new boolean defaults to false through the existing tolerant configuration loader. No conversion is needed for existing settings. Earlier builds can still load the saved manual selection from `theme` and `custom_theme`.
