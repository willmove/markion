# GPUI 0.3.0 in Markion

## Reproduce the overrides

Run `python scripts/check-gpui.py` with Python 3.11+ and Git. It reads the local Cargo cache or an explicit `--cache DIR` of published archives. Only `--fetch` permits downloading missing crates from crates.io. [The series](patches/series.json) declares the upstream digests, packaging exclusions and exact order per crate. The verifier unpacks each pristine archive to a temporary directory, applies only Markion's differences and checks every file including LICENSE-APACHE. Only RS, TOML, Markdown, WGSL and TXT line endings are normalized. A mismatch fails without writing the tracked sources. The normal Cargo build does no replay. `python scripts/test-gpui-check.py` covers failure and retirement cases.

| Patch suffix and scope | Behavior and retirement test |
| --- | --- |
| manifest, all packages | Drop excluded examples and package targets. Remove when the clean manifest builds under our explicit omissions and locked workspace tests pass. |
| desktop, core | Native data types, pointer handling, scale and prompt lifecycle. Check file drop after key input, input-method bounds at 150%, and prompt dismissal. |
| test-support, core | Window, color and accessibility probes. Run compact chrome tests and native move assertions. |
| layout and text, core | Estimated lists, table sizing and punctuation wrapping. Test long lists, uneven columns and CJK wrapping. |
| desktop, file-chooser, wayland and x11, Linux | Exercise startup, fallbacks, activation, XIM focus, both selection transports, blur and portal cancellation on the relevant backend. |
| desktop and clipboard, macOS | Check activation, titlebar inset, minimize/restore and rich clipboard round trips. |
| desktop, clipboard and input-frames, Windows | Check acrylic, pointer shapes, CF_HTML including busy clipboard, and `cargo test --test windows_input_frame`. |
| desktop and text, wgpu | Check startup on software and hardware adapters, X11 fallback, weight and italic fallback. |

For each upgrade, compare a clean published package with the matching local override. Recreate reviewed per-behavior unified diffs with paths relative to that package and record changes in the series. Trial retirement in a disposable checkout by removing a patch and its series entry together and rebuilding the candidate tree there. Retire only when upstream passes the listed behavior checks without the patch, replay is exact and all selected platform packages share a release. If a check fails, keep the previous series, lock and overrides together. UI changes alone do not require a toolkit patch.

## Provenance

The source overrides in this directory come from the published 0.3.0 crates at upstream commit `531fd5df2f7fb9c6f8406f885c5254dfa5755ba9`. The root lockfile resolves the rest of the GPUI family from crates.io. Each local crate retains its Apache-2.0 license. The vendored manifests omit upstream example, benchmark, and integration-test targets. [GPUI release](https://github.com/zed-industries/gpui/releases/tag/v0.3.0)

| Crate | Published package SHA-256 |
| --- | --- |
| `gpui` | `92c8921628e3982138048a3f759d156040a440ca299c99977a8472e4c311035c` |
| `gpui_platform_linux` | `661f1ddbc3dd778f083f4bdffc931dfc13ad02c6d4c1b6b434c4b85dbcf12f51` |
| `gpui_platform_macos` | `c824aeadb7d718d6407c7cb61912844a89e948085419446b641af737657d3afd` |
| `gpui_platform_windows` | `95287a8a84146797f782a341fabb59650cb433cb24c5b02711406c3a5b30b700` |
| `gpui_renderer_wgpu` | `4e18c61ed6fc8c58788a14d847138a601f80e35298c7a51c03e5063624ab1a60` |

- **Core** carries native HTML clipboard representations, pointer hit testing for external file drops after keyboard use, interface zoom and IME coordinate translation, in-window prompt lifecycle, whole-list scrollbar estimates, weighted table columns, and the closing-punctuation wrap guard. Test support exposes native move requests, painted colors, and accessibility action simulation.
- **Windows** carries CF_HTML, bounded clipboard retries with an owning window, input-driven frame requests, native grab cursors, and Desktop Acrylic synchronized with the D3D11 clear color through a GPUI window hook.
- **macOS** carries HTML on the pasteboard, restores minimized windows on activation, and exposes title-bar geometry for Compact chrome.
- **Linux** carries HTML under X11 and Wayland, X11 XIM InputContext reuse with explicit focus/unfocus/destroy lifecycle and caret positioning before key forwarding, composition cleanup and the patched XIM decoder, X11 backdrop blur and Deepin title-bar integration, Wayland launch activation tokens, and Wayland blur capability updates and rounded blur regions.
- **Linux path prompts** use the desktop portal first. If the bus, service or chooser interface is missing, GPUI runs Zenity asynchronously. FileChooser versions 1 and 2 still handle files, while Zenity handles folders. Portal cancellation and access denial never trigger a second dialog. See `gpui_platform_linux/src/linux/file_chooser.rs`.
- **Linux startup** exposes display connection and first successful wgpu submission through the optional `gpui::linux_graphics` observer. X11 and Wayland signal readiness only after a successful draw. Transient surface failures request redraw, consecutive rendering failures clear the atlas at five and stop forced redraws at ten. Linux device recovery permits software adapters and uses a cooldown instead of sleeping on the event loop.
- **CPU adapter order** prefers GL over Vulkan on Linux when both software adapters have the same priority. Ubuntu 22.04 under Xvfb can accept Vulkan frames from the system Lavapipe driver yet display a completely black window. Explicit Vulkan and hardware adapter selection remain available.
- **wgpu** carries the Linux font-style fallback for weight and synthetic italic, honors `WGPU_BACKEND` and includes each adapter's rejection reason in startup errors. On Linux X11, if the normal XCB path fails and OpenGL is enabled, it tries EGL's Xlib platform using the same X11 window ID. Shared windows use the display type of the selected context.

GPUI 0.3.0 provides the international Win32 key routing, DirectWrite font lookup, X11 raw handles, macOS behind-window blur, and list scroll-to-caret behavior used by Markion. When updating GPUI, compare those upstream paths and the local changes against the new published sources, then run the workspace tests and desktop checks before removing an override.
