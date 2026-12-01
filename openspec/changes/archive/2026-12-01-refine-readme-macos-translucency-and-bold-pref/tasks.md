## 1. macOS translucency and unified topmost title bar

- [x] 1.1 Update vendored GPUI macOS window support: switch `BlurredView` to `NSVisualEffectMaterial::UnderWindowBackground` + `BehindWindow`, expose `Window::titlebar_height()`, and implement `MacWindow::start_window_move()`.
- [x] 1.2 Enable `appears_transparent: true` on macOS in `src/app/bootstrap.rs`, add the unified `macos-titlebar` strip above the `.relative()` workspace/overlay container in `src/app/root_view.rs`, and account for `macos_titlebar_inset` in `src/app/window_controls.rs` and search-overlay dragging.
- [x] 1.3 Tune macOS translucency alpha constants in `src/app/compact_chrome.rs` so frosted chrome is subtle and legible, and update/add tests in `src/app/compact_chrome_tests.rs`.

## 2. Concise, default-on punctuation-adjacent bold preference

- [x] 2.1 Default `punctuation_adjacent_bold` to `true` in `src/model.rs` and `src/storage/preferences.rs` (`deserialize_bool_or_true`).
- [x] 2.2 Shorten and clarify `Msg::PrefPanelPunctuationAdjacentBold` across all eight locales in `src/i18n.rs` and `src/i18n/ko.rs`.
- [x] 2.3 Update preference default/persistence/reset tests in `src/lib.rs`, `src/storage/preferences.rs`, and `src/app/tests.rs`.

## 3. Multilingual README refresh

- [x] 3.1 Refresh `README.md` and `README.zh-CN.md` with stronger highlight presentation, `v0.6.5` downloads, and the second-to-last "Recent updates" / "近期更新" section, plus update `docs/project-status.md` to reflect published `v0.6.5`.
- [x] 3.2 Synchronize `README.zh-TW.md`, `README.ja.md`, `README.ko.md`, `README.fr.md`, `README.de.md`, and `README.es.md` with equivalent highlights, `v0.6.5` links, and localized second-to-last "Recent updates" headings.

## 4. Verification

- [x] 4.1 Run `openspec validate refine-readme-macos-translucency-and-bold-pref` and `cargo test --workspace` and verify all gates pass.
