# Design

## Context

See `proposal.md` for motivation. Two UI rendering paths are involved:

1. **Linux Compact translucency (`vendor/zed/crates/gpui` + `src/app/compact_chrome.rs`)**:
   - `compact_chrome.rs` calls `window.set_background_appearance(WindowBackgroundAppearance::Blurred)` on non-Windows platforms and splits tint opacity only on `#[cfg(target_os = "macos")]` vs `#[cfg(not(target_os = "macos"))]`.
   - On Linux X11 (including UOS 25 DDE running `kwin_x11`), GPUI's `X11Window::set_background_appearance` updates Vulkan swapchain transparency (`SurfaceInfo { format: Bgra8Unorm, alpha: PreMultiplied }`) without setting `_KDE_NET_WM_BLUR_BEHIND_REGION`, even though KWin advertises `_KDE_NET_WM_BLUR_BEHIND_REGION` on the root window and runs its `blur` effect.
   - As a result, Linux inherited Windows Acrylic's `0.82` opacity with zero compositor blur, letting desktop icons bleed through sharply.

2. **Pane scrollbars (`src/app/root_view.rs` -> new `src/app/scrollbar.rs`)**:
   - Every scrollable surface (`PaneScrollTarget`, 14 targets across editor, Visual Edit, preview, Files, Outline, Preferences, Markdown Reference, and Examples Gallery) renders via `pane_scrollbar_view` or `list_pane_scrollbar_view`.
   - Currently the thumb is statically `9px` wide at `100%` `palette.muted` opacity whenever `max_scroll > 1px`.

## Goals / Non-Goals

**Goals:**
- Enable real X11 behind-window blur on compositors supporting `_KDE_NET_WM_BLUR_BEHIND_REGION` (UOS `kwin_x11`, KDE Plasma X11) and query compositor blur support uniformly across Linux X11 and Wayland.
- Calibrate Linux secondary-panel and chrome-item translucency opacities for both blurred and unblurred Linux sessions while keeping macOS and Windows unchanged.
- Replace static heavy scrollbars with sleek, pill-shaped, auto-hiding overlay scrollbars that smoothly animate width and opacity across four visual tiers (`Hidden` -> `Subtle` -> `Expanded` -> `Dragging`) with zero layout shift and zero steady-state frame cost once settled.

**Non-Goals:**
- Changing macOS `BlurredView` or Windows `DwmSetWindowAttribute` backdrop behavior or opacity constants.
- Modifying Markdown parsing, per-document-version derived caches, syntax highlighting memoization, cached editor text handles, or bounded file-tree row rendering.
- Changing scrollbar drag-to-offset math or Split Preview Sync-scroll driver semantics.

## Decisions

### 1. X11 behind-window blur, Deepin/UOS integrated title bar, and blur-support query in vendored GPUI
- Add `_KDE_NET_WM_BLUR_BEHIND_REGION` and `_DEEPIN_NO_TITLEBAR` to `XcbAtoms` in `vendor/zed/crates/gpui/src/platform/linux/x11/window.rs`.
- In `X11Window::set_background_appearance`, set `_KDE_NET_WM_BLUR_BEHIND_REGION` (`CARDINAL`, format 32, empty slice `&[]` for full-window blur behind translucent pixels) when `WindowBackgroundAppearance::Blurred`, and delete the property otherwise.
- During `X11WindowState::new` (before `map_window`), when `params.titlebar` sets `appears_transparent = true`, `params.kind == WindowKind::Normal`, `client_side_decorations_supported` is true, and root `_NET_SUPPORTED` advertises `_DEEPIN_NO_TITLEBAR`, set `_DEEPIN_NO_TITLEBAR(CARDINAL) = 1` on `x_window` and record `integrated_titlebar = true`. On UOS `kwin_x11` (Deepin Chameleon), this removes only the opaque system titlebar while keeping native rounded corners, drop shadow, 8-edge resize borders, and corner-clipped behind-window blur. Non-Deepin X11 sessions leave `integrated_titlebar = false` and stay untouched.
- Expose `Window::backdrop_blur_supported(&self) -> bool` and `Window::uses_integrated_titlebar(&self) -> bool` via `PlatformWindow`.
- In Markion (`bootstrap.rs`, `window_controls.rs`, `compact_chrome.rs`, `root_view.rs`), enable `appears_transparent: true` on macOS and Linux; when `window.uses_integrated_titlebar()` is true and not fullscreen, render `linux_titlebar_row` (`34px` height, matching `COMPACT_BAR_HEIGHT`) directly above `compact_row`/Standard menu bar with `secondary_panel_background(palette)`, centered active window title, right-side minimize/maximize-restore/close controls, drag/double-click/right-click native window menu, and include its height in `top_titlebar_inset(window)` so overlays and viewport sizing stay aligned.
- *Alternative considered*: Using `_MOTIF_WM_HINTS` borderless CSD on X11. Rejected because KWin strips native rounded corners, drop shadows, and native resize borders under Motif borderless hints, whereas `_DEEPIN_NO_TITLEBAR` preserves all three natively on UOS/Deepin.

### 2. Platform-specific Linux tint opacity tiers in `compact_chrome.rs`
- Keep macOS (`0.85` / `0.56` / `0.58`) and Windows (`0.82` / `0.46` / `0.56`) untouched.
- On Linux (`#[cfg(target_os = "linux")]`), store `compact_backdrop_blurred: bool` alongside `compact_backdrop_applied` in `MarkionApp` when `sync_compact_backdrop` applies the backdrop:
  - Blurred Linux (`backdrop_blur_supported() == true`, e.g. UOS/KDE KWin): `SECONDARY_PANEL_BACKDROP_ALPHA_LINUX_BLURRED = 0.90`, `CHROME_ITEM_SURFACE_ALPHA = 0.66`, `CHROME_ITEM_ACTIVE_ALPHA = 0.68`.
  - Unblurred Linux (`backdrop_blur_supported() == false`, e.g. GNOME/Mutter, Xfce): `SECONDARY_PANEL_BACKDROP_ALPHA_LINUX_UNBLURRED = 0.94`, `CHROME_ITEM_SURFACE_ALPHA = 0.74`, `CHROME_ITEM_ACTIVE_ALPHA = 0.76`.
- *Alternative considered*: Disabling translucency completely on unblurred Linux. Rejected so the Preferences toggle still produces an observable, subtle translucent tint on GNOME/Mutter without hurting legibility.

### 3. Stateful animated overlay scrollbars in `src/app/scrollbar.rs`
- Data flow (UI-only state; never touches `MarkdownDocument`, derived caches, or editor text handles):
  - `MarkionApp` holds `pane_scrollbars: HashMap<PaneScrollTarget, PaneScrollbarState>`.
  - Each `PaneScrollbarState` stores `(pane_hovered, track_hovered, target_tier)` plus an interruptible transition `(from_width, from_alpha, to_width, to_alpha, started_at, duration)`.
  - Visual tiers:
    - `Hidden`: width `3.0px`, alpha `0.0` (skipped during paint when `alpha <= 0.004`).
    - `Subtle` (pane hovered): width `4.0px`, alpha `0.26` (`palette.muted`).
    - `Expanded` (right-edge gutter/thumb hovered): width `7.0px`, alpha `0.58` (`palette.muted`).
    - `Dragging` (active thumb drag): width `7.0px`, alpha `0.76` (`palette.muted`).
  - Transitions use cubic ease-out (`150ms` reveal/expand, `200ms` collapse/hide, `100ms` drag-engage). Re-targeting mid-transition captures the current interpolated `(width, alpha)` as the new start state so rapid mouse entry/exit never snaps or flickers.
- Hitboxes & occlusion:
  - Keep the outer `.id(id).debug_selector(...)` container mounted at the right edge (`w = 14px`, `right = 0px`, spanning thumb/track) whenever `max_scroll > 1px` so existing debug bounds and direct-drag tests keep working unchanged.
  - Inside `canvas::prepaint`, register `pane_hitbox` (`viewport_bounds`, `HitboxBehavior::Normal`), `track_hitbox` (right `14px` gutter over full viewport height, `HitboxBehavior::Normal`), and `thumb_hitbox` (thumb vertical span x right `14px` gutter, `HitboxBehavior::BlockMouseExceptScroll`, with `CursorStyle::Arrow` so hovering the thumb switches cleanly out of text `IBeam`).
  - `MouseMoveEvent` updates hover state from `pane_hitbox.is_hovered(window)` and `track_hitbox.is_hovered(window) || thumb_hitbox.is_hovered(window)` and notifies `MarkionApp` only when the effective tier changes.
  - `MouseExitEvent` clears `pane_hovered` and `track_hovered` for non-dragging targets so leaving the window always fades scrollbars out.
  - During `paint`, if a previously hovered pane is now occluded (e.g. Preferences modal opened via keyboard shortcut so `!pane_hitbox.is_hovered(window)`), clear the stale hover smoothly without ever triggering false `false -> true` hover from uninitialized `(0, 0)` mouse coordinates at startup.
  - While an animation is active (`elapsed < duration`), schedule `window.on_next_frame` to notify `MarkionApp`; once settled, schedule nothing (0% idle overhead).
  - Paint the pill thumb directly via `window.paint_quad(fill(pill_bounds, color).corner_radii(px(width / 2.0)))`, right-aligned `3px` inside the pane's right edge so expanding inward from `3px` -> `4px` -> `7px` causes zero layout shift.
- *Alternative considered*: GPUI `AnimationExt::with_animation` keyed on tier ID. Rejected because `AnimationElement` resets from `0.0` on ID change and cannot capture intermediate `(width, alpha)` on mid-flight reversal (mouse enter then quick leave).

## Risks / Trade-offs

- [UOS `kwin_x11` may ignore an empty `_KDE_NET_WM_BLUR_BEHIND_REGION` property and require explicit rectangle coordinates] → Verify live on this UOS 25 host immediately after building; if needed, send `[0, 0, width, height]` in device pixels on appearance change and resize.
- [Too-high or too-low Linux tint alpha on light vs dark themes] → Visually verify both Paper (light) and Ink/GitHub Dark (dark) over busy desktop icons on UOS 25 via screenshot inspection and tune within the spec contract if needed.
- [Unit tests asserting `PANE_SCROLLBAR_THUMB_WIDTH` drag coordinates] → Set `PANE_SCROLLBAR_THUMB_WIDTH = PANE_SCROLLBAR_HOVER_WIDTH = 7.0` and keep the thumb hit zone `14px` wide at the right edge so `bounds.right() - 2. - PANE_SCROLLBAR_THUMB_WIDTH / 2.` stays dead-center inside the hit target, and direct `MouseDownEvent` without prior hover still grabs and transitions to `Dragging`.
