# Verification of Linux graphics startup

## Environment

Ubuntu 22.04 x86_64 in a disposable WSL distribution, Mesa llvmpipe (LLVM 15), no /dev/dri, Xvfb and nested Weston with a real Wayland input seat. The Rust build used the locked dependencies with warnings denied. Windows ran the workspace suite.

## Results

- `cargo test --workspace --locked` on Windows passed 2,715 tests with 6 ignored. The existing unused Windows test helper warning for `file_url_paths` remains.
- `cargo build --locked --bin markion` on Linux passed. The Linux binary tests filtered to `linux_renderer::`, `renderer_fallback::`, `external_open::` and `startup_alert::` passed all 23 tests. WSL's virtual loopback refused a listener created in a non-main test thread even in a separate minimal Rust program. The suite ran with a private Linux network namespace containing only loopback. Real editor handoff also passed on the original WSL network.
- The system software Vulkan path on X11 initially reported submission but produced an all-black screenshot. On the same X server software OpenGL showed 759 colors in the sample window and after resize. With automatic selection the final document check showed 784 colors.
- `scripts/test-linux-renderer-startup.sh` passed as an unprivileged user with the final Linux binary. It checked display-free diagnostics, an unreachable Wayland socket followed by X11, a second document routed to that same editor, the next launch using its cached choice, a native Vulkan loader SIGSEGV followed by GL and a non-blank window, then Wayland-only first submission.
- A test loader that stalled in Vulkan initialization reached the 15-second deadline. A new GL process opened the original document with 759 colors. In a simulated package layout, forced startup errors produced one final report and exit code 1. The disabled, automatic and forced modes made zero, one and one private driver attempts respectively.
- An instrumented copy of the Linux checkout exercised two surface reconfigurations, six consecutive errors, ten consecutive errors, and loss of a software device after presentation. The first two recovered in process. Ten errors triggered an alternate backend. The lost device recovered on software GL in the same process and continued rendering after resize. Instrumentation was excluded from the final rebuild.
- Shell syntax checks and `scripts/test-pacman-launcher.sh` passed. The workflow YAML parsed, Cargo formatting and diff checks passed, and OpenSpec strict validation passed.

## Remaining coverage

This verification did not run the changed GitHub workflow, rebuild release artifacts or exercise ARM64 hardware, physical GPUs, proprietary drivers or every VM compositor. The Linux release jobs now run the new tests for x86_64 and ARM64. The Ubuntu 22.04 check uses the installed DEB. A successful Wayland queue submission alone cannot prove visible pixels.
