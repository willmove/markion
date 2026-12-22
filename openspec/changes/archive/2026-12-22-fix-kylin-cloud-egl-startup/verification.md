# Kylin cloud desktop verification

The Wuying Kylin V10 23.03 report for commit `8711ad32` shows a standalone debug build reaching window initialization. Vulkan enumerates no devices. The only adapter is llvmpipe (LLVM 11.0.0, OpenGL, CPU). The XCB surface advertises no formats and the process segfaults on the X11 EGL retry. The user reproduced the same sequence with `WGPU_BACKEND=gl`, `LIBGL_ALWAYS_SOFTWARE=1` and only `50_mesa.json` enabled. The other vendor and Vulkan errors disappear while the crash remains.

The cloud machine has Mesa 20.0.8-0kylin3k23.10, libegl1 1.3.2 and libvulkan1 1.2.131. Its Vulkan directory contains Intel and Radeon manifests. The following GDB stack and graphics trace were captured locally on Ubuntu 20.04 in WSL with Xvfb, glibc 2.31 and the original Focal Mesa 20.0.4 packages (LLVM 9). The updated Focal drivers use Mesa 21.2.6 (LLVM 12) and pass even on the baseline.

## Isolating the failures

- With Mesa 20.0.4, the baseline reaches the same XCB rejection and segfaults in `libEGL_mesa.so.0` while wgpu-hal initializes the X11 EGL display. The Rust frames include `initialize_display` and `create_window_context`.
- A minimal EGL probe initialized and terminated the surfaceless display, then called `eglGetPlatformDisplay(EGL_PLATFORM_X11_KHR, EGL_DEFAULT_DISPLAY, attributes)` and `eglInitialize`. The terminator-only list failed 12/12 times with exit 139. The explicit X11 screen list succeeded 12/12 times. The fix uses the screen supplied by GPUI.
- Resolving the segfault alone exposed a second failure. Mesa advertises compute and storage extensions on GLSL 330, but Naga cannot compile the indirect-call validator for that target. Suppressing just the validator and using texture instance data led to a window with dots for text. An API trace showed two texture units and no matching sampler assignments. Qualifying both capabilities by GLSL version restores the existing texture path and binding logic without suppressing validation.
- On desktop GL 3.3, Mesa rejected `glDrawBuffers([GL_BACK])` every frame. Selecting the same buffer with `glDrawBuffer` eliminated the errors.

## Standalone checks

The Linux development build kept debug assertions, omitted debug symbols and used unoptimized dependencies for the local iteration. Each successful run opened a file with spaces in its name, rendered a heading and Chinese body text, typed and saved a marker, resized to 997 × 611, closed and reopened the file. The saved text was visible after reopening.

| Configuration | Result |
| --- | --- |
| Mesa 20.0.4 llvmpipe, no usable Vulkan ICD | Passed |
| Same driver with only the Mesa EGL vendor and `WGPU_BACKEND=gl` | Passed |
| Mesa 20.0.4 with only Intel and Radeon Vulkan manifests, no graphics overrides, X11 screens 0 and 1 tested separately | Both passed |
| Mesa 20.0.4 softpipe and an isolated OpenGL ES run | Both passed |
| Mesa 21.2.6, standard settings and a forced desktop GLSL 330 test | Both passed |

The Xvfb sessions have no physical input device or XIM server. They emit input warnings even on the working baseline. These tests cover typed Latin text and rendered Chinese text. They do not exercise an interactive Chinese input method.

The new minimum-runtime check rejected the original executable on SIGSEGV and the intermediate dotted-text executable on low text coverage (211 dark pixels in the document crop). The fixed executable passed with the original and updated Focal drivers. Windows `cargo test --workspace --locked` passed 2,680 tests with 6 ignored. Workspace formatting and rustfmt checks on both changed renderer files passed.

## Release regression checks

The Linux binary at `38976d38` was built with `cargo build --release --locked`, the default thin LTO and one codegen unit. Both Linux font style tests passed in the development profile. The local package checks replaced the executable in the previous test packages, regenerated DEB checksums and restored the AppImage runpath. They used the previous package assets and private Vulkan stack. No release was published.

- All nine scenarios in `scripts/verify-linux-glibc.sh` passed. They check the glibc 2.31 baseline, standalone Mesa 20 and updated Mesa, explicit Vulkan, normal DEB startup, automatic and forced recovery and retry limits. The application ELF imports require at most glibc 2.30.
- The installed DEB and AppImage in extract-and-run mode also passed editing, save, resize, close and reopen with Mesa 20.0.4 in the isolated Intel and Radeon configuration. Both selected llvmpipe on the system OpenGL path without environment overrides or private Vulkan.
- The same release binary passed the edit and reopen test on Mesa 21.2.6 with desktop GL and GLSL capped to 4.1/410, 4.2/420 and 4.3/430 in separate processes. This exercises both sides of the GLSL capability check.
- The earlier Kylin VMware test used Mesa 21.2.6 and the older `8711ad32` branch. Its successful launch did not exercise the Mesa 20.0 failure. The local tests above are separate from confirmation on the user's Wuying desktop.
