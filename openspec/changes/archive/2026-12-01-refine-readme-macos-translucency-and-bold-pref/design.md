## Context

1. **macOS translucency & topmost bar**:
   - In vendored GPUI (`vendor/zed/crates/gpui/src/platform/mac/window.rs`), `BlurredView` initializes `NSVisualEffectView` with `NSVisualEffectMaterial::Selection` and removes internal tint layers in `updateLayer`. On macOS 27, `.selection` no longer owns a `CABackdropLayer`, so `BlurredView` renders completely unblurred clear glass. Switching to `NSVisualEffectMaterial::UnderWindowBackground` + `NSVisualEffectBlendingMode::BehindWindow` restores the `CABackdropLayer` Gaussian blur while keeping `remove_layer_background` working so Markion's theme color supplies the tint.
   - Because macOS `BlurredView` strips Apple's own material fill/tone layers, Markion's `0.82` secondary-panel alpha lets 18% raw desktop luminance through. Raising macOS `SECONDARY_PANEL_BACKDROP_ALPHA` to `0.91` (with tuned translucent item overlay alphas `0.68` / `0.66`) yields refined, high-legibility frosted glass on both light and dark themes while keeping Windows/Linux untouched at `0.82`.
   - Because `src/app/bootstrap.rs` opens the window with `TitlebarOptions { appears_transparent: false }`, AppKit places an opaque native title bar above `contentView` (above the Compact tab row). Setting `appears_transparent: true` on macOS extends `contentView` and `BlurredView` behind the native traffic lights.

2. **macOS title bar geometry and overlays**:
   - Expose `Window::titlebar_height(&self) -> Pixels` (backed by `MacWindowState::titlebar_height()`, which computes `frame.height - contentLayoutRect.height` = `32px` on macOS 27, `28px` on macOS 11–15, `0px` in fullscreen/tests/non-macOS) and implement `MacWindow::start_window_move()` via `performWindowDragWithEvent:` so dragging the transparent title bar works natively alongside `titlebar_double_click()`.
   - Render the macOS title bar strip (`macos-titlebar`) as the top sibling above the `.relative()` workspace/overlay container in `src/app/root_view.rs`. Painting it with `self.secondary_panel_background(palette)` makes it match the Compact tab row seamlessly when translucent and fall back to solid `palette.panel_bg` when translucency is off or in Standard mode. Placing it above the `.relative()` container preserves every menu, submenu, AI panel, and modal top offset automatically; `window_controls::content_viewport_size(window)` subtracts the active title bar height and search-overlay drag converts window coordinates by the same vertical inset.
   - `sync_window_title` still updates `NSWindow.title` so macOS Mission Control, Window menu, and accessibility retain `Markion - <file>`.

3. **Punctuation-adjacent bold preference**:
   - Change `AppPreferences::default().punctuation_adjacent_bold` to `true` in `src/model.rs` and switch `PreferencesFile.punctuation_adjacent_bold` to `deserialize_bool_or_true` in `src/storage/preferences.rs`.
   - Keep `MarkdownDocument::with_state` and `pulldown-cmark` parser defaults unchanged (`false`); `MarkionApp` continues propagating `preferences.punctuation_adjacent_bold` to open and newly created tabs without touching per-version caching or edit history.
   - Shorten `Msg::PrefPanelPunctuationAdjacentBold` in all 8 locales (`src/i18n.rs`, `src/i18n/ko.rs`).

4. **Multilingual README refresh**:
   - Reorganize all 8 `README*.md` files so the hero leads directly into prominent product highlights, v0.6.5 downloads, the four editing modes & full workflow capabilities (including the block-menu capture), inspectable performance benchmarks, limitations, then **"Recent updates / 近期更新"** as the second-to-last section, followed by **"Build and contribute / 构建与贡献"** as the final section. Preserve all legacy anchors and evidence links.
