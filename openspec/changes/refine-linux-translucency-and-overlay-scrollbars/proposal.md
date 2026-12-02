# Proposal

## Why

On Linux X11 desktops such as UOS 25 (`kwin_x11`), Markion's translucent Compact mode currently paints secondary surfaces at Windows Acrylic's `0.82` opacity without requesting behind-window compositor blur, leaving underlying desktop icons sharply visible through the sidebar and hurting legibility. In addition, right-side vertical scrollbars across the editor, Visual Edit, preview, Files, Outline, and modal panes are always painted as thick (`9px`), fully opaque bars that add heavy visual noise when not interacting with them.

## What Changes

- Enable X11 behind-window blur (`_KDE_NET_WM_BLUR_BEHIND_REGION`) in GPUI's X11 window backend when `WindowBackgroundAppearance::Blurred` is requested, and clear it when opaque.
- On Linux X11 compositors supporting `_DEEPIN_NO_TITLEBAR` (such as UOS 25 `kwin_x11`), suppress the opaque server-side titlebar while keeping native rounded corners, shadows, and resize borders, and render a unified topmost titlebar strip above the tab bar sharing the same translucent frosted backdrop, active window title, window controls, drag, double-click maximize, and native window menu.
- Expose behind-window blur support from GPUI's platform window (`backdrop_blur_supported`) and calibrate Linux secondary-panel and chrome-item tint opacities separately from Windows Acrylic and macOS, using a higher frosted-tint opacity when compositor blur is available and an even higher readability-preserving opacity when compositor blur is absent.
- Redesign pane overlay scrollbars (`pane_scrollbar_view` / `list_pane_scrollbar_view`) across all scrollable panes (source editor, Visual Edit, rendered preview, left/right Files and Outline panes, Preferences, Markdown Reference, and Examples Gallery) to auto-hide when not hovered or dragging, and smoothly animate from thin and softly translucent on pane hover to thicker and more prominent on scrollbar-track hover and thumb drag.

Non-goals: changing macOS or Windows translucency tuning, adding a user-configurable opacity slider, altering scrollbar drag math or Sync-scroll semantics, or changing per-document-version Markdown caching and bounded file-tree rendering invariants.

## Capabilities

### New Capabilities

### Modified Capabilities

- `chrome-platform`: Add Linux X11 behind-window blur and calibrated Linux translucency tint opacity, and refine right-side pane scrollbars to auto-hide when idle and smoothly reveal/expand from thin and translucent to thicker and more prominent on hover and drag.

## Impact

- `vendor/zed/crates/gpui/src/platform.rs`, `window.rs`, `platform/linux/x11/window.rs`, `platform/linux/wayland/window.rs`, and `platform/test/window.rs` (X11 blur property + blur capability query).
- `src/app/compact_chrome.rs` and `src/app/compact_chrome_tests.rs` (Linux tint opacity tiers + blur-aware backdrop state).
- `src/app/scrollbar.rs` (new focused module), `src/app/root_view.rs`, `src/app/mod.rs`, `src/app/application.rs`, and `src/app/tests.rs` (auto-hiding animated overlay scrollbars across all `PaneScrollTarget` surfaces).
- Preserves all document-version Markdown caches, syntax highlighting memoization, cached editor text handles, bounded file-tree row rendering, and GPUI-free `crates/*` workspace invariants.
