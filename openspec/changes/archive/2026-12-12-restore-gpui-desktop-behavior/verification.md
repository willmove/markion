# Desktop verification on 2026-12-12

Tested local debug builds with GPUI 0.3.0, isolated settings and temporary documents. The Windows comparison used the published v0.7.5 portable executable as the baseline. No user settings or release artifacts were changed.

## Windows 11, build 26300

With Compact mode active, put a solid blue window directly behind the active Markion window, then change it to red. Sample the same blank points on the toolbar, visible left sidebar, status bar and document after each change. The three chrome samples matched each other in every run.

| Build and mode | DWM backdrop type | Chrome over blue | Chrome over red | Document |
| --- | --- | --- | --- | --- |
| v0.7.5, translucency on | 3 | `#FFFFFF` | `#FFFFFF` | `#FFFFFF` |
| Fixed, translucency on | 3 | `#E9E9FF` | `#FFE7E7` | `#FFFFFF` |
| Fixed, translucency off | 0 | `#FFFFFF` | `#FFFFFF` | `#FFFFFF` |
| Fixed, DirectComposition disabled | 0 | `#FFFFFF` | `#FFFFFF` | `#FFFFFF` |

The same DWM attribute on the first two rows isolates the renderer change. The colors are observations for this desktop and light theme. Other system themes and DWM settings can change the RGB values.

Run the native regression test in two separate processes on an Acrylic-capable Windows desktop.

```powershell
cargo test --locked --bin markion windows_compact_backdrop_native_alpha -- --ignored --nocapture
$env:GPUI_DISABLE_DIRECT_COMPOSITION = '1'
try {
    cargo test --locked --bin markion windows_compact_backdrop_native_alpha -- --ignored --nocapture
} finally {
    Remove-Item Env:GPUI_DISABLE_DIRECT_COMPOSITION
}
```

The D3D11 alpha sequence for toolbar, sidebar and status bar was 209, 255, 209, 255 across enabled, disabled, re-enabled and Standard mode. Document alpha was always 255. The fallback swap chain yielded 255 throughout.

For clipboard verification, publish CF_DIB and CF_UNICODETEXT together with two rows of tab-separated cells. In the active test document, Ctrl+V produced a Markdown table and Ctrl+Alt+V preserved the TSV. Save and compare the file after each paste and after a single Ctrl+Z. Both undo operations restored the original text. The test restored the original clipboard.

## Ubuntu 24.04.5 LTS, WSL2, WSLg 1.0.73.2

- Built the Linux executable with `cargo build --locked --offline`. On the WSLg desktop, the native Wayland window opened a test document and committed successive buffers. X11 exposed a 32-bit window with toolbar alpha 240 and document alpha 255.
- Under Xvfb, toggling the advertised X11 blur property between launches gave toolbar alpha 240 without blur and 230 with blur. The document stayed at 255.
- A temporary Weston 13 test module advertised the staging background-effect protocol and toggled the blur capability on, off and on. The Wayland trace showed creation, destruction and recreation of the surface effect. Over the same blue background, the common chrome color changed from `#E6E6F8` to `#F0F0FB` and back. The floating region expanded from 1142 pixels on the top scanline to 1160 in the middle. Maximizing produced a single 1440 × 928 rectangle.
- This exercised real window rendering and simulated capability changes using Mesa software rendering. It did not measure optical blur quality on a native KDE desktop or exercise the legacy KWin protocol against KWin.

## Regression coverage

- `cargo test --workspace --locked` on Windows passed 2550 tests with 6 ignored. The ignored native alpha test ran separately in both configurations. The five remaining ignored cases depend on external conversion tools or live services.
- On Linux, 12 focused chrome, accessibility and clipboard tests and 2 font-style integration tests passed.
- The native editing replay passed all nine observations on Windows D3D11, X11 Vulkan, X11 OpenGL and Weston Wayland Vulkan. It covered four document sizes from 100 to 1024 KiB, clipboard text and HTML, tables, folding, IME callbacks and undo. IME replay used application callbacks. A physical IME and macOS were outside this run.
- The accessibility test checked named workspace and localized dialog focus in the GPUI accessibility tree. It did not exercise a screen reader.
- Workspace formatting, formatting of changed GPUI Rust files, Git whitespace checks and strict OpenSpec change validation passed.
