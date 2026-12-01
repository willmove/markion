## Why

Markion's README currently leads with a changelog table for an older version (`v0.6.4`) instead of putting core product strengths first; the General Preferences toggle for punctuation-adjacent bold uses overly technical phrasing (`允许标点后的粗体结束标记紧接文字`) and defaults off; and on macOS 27 (`macOS` Sequoia/Tahoe+ builds), Compact-mode translucency appears overly transparent (because GPUI's `NSVisualEffectMaterial::Selection` lacks a `CABackdropLayer` and the tint alpha is too low) while the topmost native title bar above the tab row remains completely opaque.

## What Changes

- **README refresh across all 8 language editions** (`README.md`, `README.zh-CN.md`, `README.zh-TW.md`, `README.ja.md`, `README.ko.md`, `README.fr.md`, `README.de.md`, `README.es.md`): elevate Markion's core strengths and capabilities immediately below the hero, update published release downloads and references to `v0.6.5`, and move release highlights to the second-to-last section titled **"近期更新"** (and localized equivalents such as **"Recent updates"**), right before "Build and contribute".
- **Concise, default-on punctuation-adjacent bold preference**: rename `PrefPanelPunctuationAdjacentBold` across all 8 UI languages to clear, concise labels (e.g., `粗体含标点无需空格` / `Bold with punctuation (no space)`), and change `punctuation_adjacent_bold` to default to `true` when missing, invalid, or reset.
- **macOS translucency and unified topmost bar**:
  - Restore behind-window Gaussian blur on macOS 27+ by switching vendored GPUI's `BlurredView` from `NSVisualEffectMaterial::Selection` to `NSVisualEffectMaterial::UnderWindowBackground` with `NSVisualEffectBlendingMode::BehindWindow`.
  - Raise macOS secondary-surface translucency opacity (`secondary_panel_background` and `chrome_item_palette`) so frosted chrome stays calm and legible without losing its translucent feel.
  - Extend the macOS window's translucent backdrop into the topmost title bar above the tab row (`appears_transparent: true` on macOS with a dynamic `titlebar_height()` strip rendering the active document title and preserving native traffic lights, window drag, double-click zoom/minimize, and fullscreen collapse).

Non-goals: publishing a new release tag, modifying Windows or Linux translucency alpha values, altering CommonMark parsing semantics when the bold preference is turned off, or touching cached-per-version Markdown derivation, syntax highlighting, or editor text-handle invariants.

## Capabilities

### New Capabilities

### Modified Capabilities

- `project-documentation`: prioritize standout product highlights across all eight README editions, update links to published `v0.6.5`, and place the "Recent updates / 近期更新" section second-to-last.
- `theme-preferences`: default `punctuation_adjacent_bold` to enabled and use concise localized preference copy across all eight UI languages.
- `chrome-platform`: restore macOS behind-window blur, tune macOS translucent surface opacity, and apply consistent translucency to the macOS topmost title bar above the tab strip.

## Impact

All eight root `README*.md` files and `docs/project-status.md`; `src/model.rs`, `src/storage/preferences.rs`, `src/i18n.rs`, `src/i18n/ko.rs`, `src/app/compact_chrome.rs`, `src/app/bootstrap.rs`, `src/app/root_view.rs`, `src/app/window_controls.rs`; minimal macOS window patches in `vendor/zed/crates/gpui/src/platform/mac/window.rs`, `vendor/zed/crates/gpui/src/platform.rs`, and `vendor/zed/crates/gpui/src/window.rs`; and corresponding unit/GPUI tests.
