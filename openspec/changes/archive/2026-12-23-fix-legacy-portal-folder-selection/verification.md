# Kylin pre-merge verification

## Candidate and build

The candidate combines main at `ffddc328` with the Kylin fixes and includes main's new save-location behavior. Both test packages were built from the same Rust 1.100.1 source tree on Ubuntu 20.04 x86_64, glibc 2.31, using the locked dependencies and default release settings. The rustc invocation contained `opt-level=3`, `lto=thin`, `codegen-units=1` and `strip=symbols`.

The local run reused the verified Mesa 24.3.4 and LLVM 15.0.7 software stack. The final rebuild used the downloaded x86_64 AppImage runtime and the release bundling and permissions scripts. No version, public tag, signing or release metadata changed.

| Artifact | SHA-256 |
| --- | --- |
| DEB | `fbc311c0476e9eb2a8d4f087e0e8fe18eb9748c625d1bee8d713ddde9517c63e` |
| AppImage | `c825fc91e82c81552d3967156c16ef225080d7163053fe29db53e58141b40ce4` |
| Application `.text` in Cargo output and both packages | `c6062698905a2f4094a7c8cea51e7d8782507422933c6d8100611cab0dce5c58` |

The DEB executable matched the build byte for byte. Linuxdeploy sets an AppImage-specific runpath, so the full ELF hashes differ.

## Desktop and regression checks

- The real GTK FileChooser v2 on Focal ignored the directory option before the fix. The new regression test also failed on that binary. After the fix, normal file picking and Save As used GTK through the portal, and folder selection used Zenity. Both packages passed selection, source preservation, editing the copy, saving, switching to a folder with a Chinese file name, reopening at 125% and clean exit.
- An isolated D-Bus fixture exercised FileChooser v3 selection, cancellation, denial and missing methods. Denied version reads did not trigger local selection. No second chooser appeared after cancellation or denial.
- A SaveFile fixture captured the D-Bus requests for UKUI and GNOME. UKUI received the format hint in the title and GNOME retained the native filter. Each session passed cancellation, `copy.md`, `备份.MARKDOWN`, an intentional `second.md.md` and a name without an extension.
- On WSL both packages selected the system OpenGL adapter backed by D3D12 on the NVIDIA GeForce RTX 5060 Laptop GPU, including both relaunches. The AppImage used extract-and-run in WSL. Nested Weston rendered Chinese natively on Wayland using the private Vulkan fallback with no X11 retry.
- Both packages also passed GPUI's native visual replay on that adapter. The standalone release executable passed the same replay on Mesa 20.0.4 llvmpipe with Vulkan unavailable. These checks covered rendering and edits in 100, 300, 600 and 1,024 KiB documents, text and HTML clipboard operations, table editing, undo, folding and IME callbacks. The replay does not exercise the system IME candidate window.
- The installed DEB and unpacked AppImage passed the glibc checks and all nine graphics scenarios including Mesa 20, explicit backend selection, fallback and controlled failure. The application required at most GLIBC_2.30. The outer runtime required GLIBC_2.14.
- The Windows workspace had 2,703 passing tests and six ignored, Linux had 2,709 passing and five ignored. Both release font tests passed. Windows used D3D11. Dependency inspection for both macOS targets confirmed Apple platform selection. Neither Windows nor macOS selected the Linux renderer. The vendored wgpu-hal library source differs from 31.0.1 only in the two GLES files.
- Native macOS, physical Linux GPUs outside virtualization and hosted release jobs were not exercised.

## VMware Kylin guest

The Kylin V10 SP1 desktop ran UKUI on X11 with Xft scale 1.25, glibc 2.31, Mesa 21.2.6 and FileChooser v3. Neither Zenity nor KDialog was installed. In the initial run, both the extracted DEB executable and the directly launched AppImage selected SVGA3D OpenGL, rendered the Chinese test document at 100% and 125% and opened a file through UKUI. The installed copy of Markion was left untouched.

Keyboard-only entry of a temporary path failed during setup. Selecting files through the Documents sidebar worked. Before the UKUI save fix, both packages displayed `copy.md` in the filename field but the resulting document was `copy.md.md`.

On 2026-12-23 the guest verified both rebuilt packages against the SHA-256 values above. The DEB was extracted with `dpkg-deb -x`, leaving the existing installation in place. The AppImage ran directly. Both used temporary profiles and test documents in the guest's Documents folder.

| Check | DEB | AppImage |
| --- | --- | --- |
| Launch at 125% and 100%, inspect Chinese headings and body text | Pass | Pass |
| Open `select.md` using UKUI and display Chinese text and bold formatting | Pass | Pass |
| Enter `copy.md` in Save As and check that exact file against the source bytes | Pass | Pass |
| Edit and save the copy, verify the edit and unchanged original bytes | Pass | Pass |
| Open the `work` folder, verify the saved workspace root and inspect `读我 中文.md` in the sidebar | Pass | Pass |
| Restart at 125% and verify the edited `copy.md` | Pass | Pass |

All six processes selected SVGA3D OpenGL and exited with status zero. The tests exercised the UKUI v3 portal without installing a chooser or changing the guest's graphics settings.
