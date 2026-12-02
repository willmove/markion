# Tasks

## 1. Linux behind-window blur and calibrated Compact translucency

- [x] 1.1 Add `_KDE_NET_WM_BLUR_BEHIND_REGION` handling to GPUI's X11 window backend (`vendor/zed/crates/gpui/src/platform/linux/x11/window.rs`) and expose `backdrop_blur_supported()` on `PlatformWindow`/`Window` across X11, Wayland, and test backends; verify `cargo check` succeeds.
- [x] 1.2 Calibrate Linux blurred and unblurred secondary-panel and chrome-item tint opacities in `src/app/compact_chrome.rs` (preserving macOS and Windows constants) and add/update tests in `src/app/compact_chrome_tests.rs`; verify `cargo test compact_chrome` passes.
- [x] 1.3 Support `_DEEPIN_NO_TITLEBAR` in GPUI's X11 window creation (`appears_transparent` + `_NET_SUPPORTED` check), expose `Window::uses_integrated_titlebar()`, render `linux_titlebar_row` above the tab bar sharing `secondary_panel_background` with centered title, window controls, drag/double-click/right-click menu, and viewport-inset accounting, and add tests in `src/app/compact_chrome_tests.rs`; verify `cargo test compact_` passes and visually verify the unified translucent titlebar on UOS 25 (`kwin_x11`).

## 2. Auto-hiding hover-expanding overlay scrollbars

- [x] 2.1 Implement the per-target overlay scrollbar state machine, interruptible width/opacity animation, hitbox occlusion handling, and `pane_scrollbar_view`/`list_pane_scrollbar_view`/`preview_list_scrollbar_view` rendering in `src/app/scrollbar.rs`, wired into `MarkionApp` (`src/app/mod.rs`, `src/app/application.rs`, `src/app/root_view.rs`); verify `cargo check` succeeds.
- [x] 2.2 Add unit and GPUI interaction tests covering idle hidden state, pane-hover slim reveal, track-hover expansion, active drag retention, mouse-exit/occlusion hide, and existing drag/overflow behavior; verify `cargo test scrollbar` and `cargo test preferences_scrollbar` and `cargo test sidebar_scrollbar` pass.

## 3. End-to-end verification on UOS Linux

- [x] 3.1 Run the full workspace test suite (`cargo test --workspace`) and verify zero regressions.
- [x] 3.2 Launch the built application on this UOS 25 (`kwin_x11`) host with isolated config, confirm `_KDE_NET_WM_BLUR_BEHIND_REGION` is applied via `xprop`, and visually inspect screenshots (light & dark themes, idle vs hovered scrollbar) to confirm legible frosted translucency and refined auto-hiding scrollbars.
