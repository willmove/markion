# Kylin startup verification

## Scope

Base commit `c5ae9a081b12` from `main`. The local packages keep version 0.8.0. No public release or updater metadata changed.

Tested on the requested running VMware Workstation guest on 2026-12-22. The guest reported Kylin Desktop V10 SP1 x86_64, kernel `5.15.0-52-generic`, UKUI X11 with 125% scaling, libc6 `2.31-0kylin9.2k0.3`, Mesa `21.2.6-0kylin0.1~20.04.2` and VMware SVGA3D. The user identified this installation as 23.03. The standard os-release file reports V10 SP1 without the point release.

## Reproduction

| Build | Observed result |
| --- | --- |
| Published v0.8.0 amd64 DEB | The loader exits before application startup. The executable imports GLIBC_2.32 through GLIBC_2.34 from libc and GLIBC_2.35 from libm. |
| Published v0.8.0 x86_64 AppImage | The same executable imports fail. Bundled libxkbcommon, libXau, libbsd and libmd also require GLIBC_2.33. |
| Unmodified main built on glibc 2.31 | The executable loads. Mesa 21.2.6 Lavapipe offers two color attachments while wgpu requests four. The XCB OpenGL attempt on SVGA3D reports no compatible surface formats. The process exits with status 1. |
| Patched DEB and AppImage | The initial adapters fail for the same reasons. Retrying OpenGL via X11 EGL selects SVGA3D. Both launches use the system driver without restarting on the private Vulkan stack. |

Published SHA-256 digests checked against the v0.8.0 release record

- DEB `9df525704510fbfbeb4bd8592155451728c88711f56b7d6b23e9f3a5c1513dac`
- AppImage `97f041de55aeb08b5f2e3996498c9d0b16cc2069f8ec5cc9900fe92353643a7b`

## Kylin desktop acceptance

The user started a local test harness in the logged-in desktop session. It extracted the DEB with `dpkg-deb -x` and ran the AppImage directly through FUSE. It used temporary home directories and Markdown documents, leaving the installed 0.8.0 package and the user's configuration intact.

Both packages displayed the Markdown title, Chinese text and bold text. The harness entered `kylin23` in the active test editor, saved with Ctrl+S, verified the file contents, closed the window and reopened the same document. The saved text and the original Chinese paragraph were present. All four fixed launches exited normally with status 0. The session logged nonfatal accessibility bus and font fallback warnings. The editor rendered Chinese text successfully.

The initial test used the development machine's faster release build with 16 codegen units and LTO disabled.

- DEB `7f153a48ee9d864ff380d4b8147c17dd7e2169b2c68da964e4d96f19144ee673`
- AppImage `26e3a9b83e29b7442240c586c3a9ab560495b2cc244048e991acbcebec4ba0b7`

## Default release profile

Rebuilt from the same source with the repository's default `[profile.release]` settings, including `lto = "thin"`, `codegen-units = 1` and symbol stripping. The build also used freshly compiled Mesa and Vulkan components. The following package SHA-256 digests matched on the build machine and inside the running Kylin guest.

- DEB `41dc158e59205a22f83abca5f021c0debe9dab4bdbadd75cc45f8a89c42cab0e`
- AppImage `bda22a6c5d8c5c8d9195b3419ee97256a29bbbc5059437e4640b41edc1954697`

The extracted DEB executable matched the release binary byte for byte (SHA-256 `2c205579ecf36c1e9377343350e4d92805c0dcc90f71766193374c972a6dd7b7`). The test ran in UKUI X11 with isolated profiles using the same package extraction and FUSE launch methods as the first round.

| Kylin release-profile scenario | Observed result |
| --- | --- |
| Default DEB and AppImage startup | Both selected VMware SVGA3D through X11 EGL without renderer overrides or a private-driver restart. The editor displayed the test heading and Chinese text. |
| Edit, save, close and reopen in each package | Both saved the exact `kylin23` insertion and preserved the rest of the Markdown, including the Chinese paragraph. The reopened documents matched the saved files. All four launches exited with status 0. |
| DEB without a usable system renderer | With invalid Vulkan and EGL manifest paths scoped to the test process, system initialization failed. One automatic restart selected the bundled Vulkan driver, rendered the document and exited with status 0. |
| AppImage with forced software rendering | With `MARKION_SOFTWARE_VULKAN=1`, the private Vulkan driver rendered the document immediately without first failing system initialization. The process exited with status 0. |

Both software scenarios selected llvmpipe with LLVM 15.0.7. No system driver files or network access policies were modified by the harness.

The first automated run showed a Kylin network prompt during DEB shutdown, exceeding the harness's five-second exit check. The DEB subsequently reopened the saved text and exited normally. A focus change during AppImage editing stopped the harness from sending further keys. These partial checks were excluded from the clean exit and editing results.

The complete DEB check ran at 17:31 local time. During that run Kylin denied two attempts to execute the AppImage before Markion started (`EACCES`). At 17:34 the user approved the Kylin execution prompt for the same AppImage. The file was executable (0755) on a mount that allowed execution. Both the initial launch and the reopen succeeded. Neither the packages nor the system security settings were changed between attempts.

## Regression checks

- Windows `cargo test --workspace --locked --jobs 3` passed 2,680 tests with 6 ignored.
- Ubuntu 20.04 `cargo test --workspace --locked --offline` passed 2,685 tests with 5 ignored. The run used Xvfb, Git 2.50.1, warnings as errors, a test profile with optimizations and debug symbols disabled and a network namespace with loopback for local HTTP tests.
- Both release font tests passed. The installed DEB and AppImage passed all eight scenarios in `scripts/verify-linux-glibc.sh` for both builds on Ubuntu 20.04 in WSL. Maximum required GLIBC versions were 2.30 for the application and 2.14 for the outer AppImage runtime. A separate Openbox session verified editing, saving and reopening with Mesa software rendering and with the D3D12 OpenGL driver exposed by WSL.
- Built Mesa 24.3.4 Lavapipe with LLVM 15.0.7 and the Vulkan 1.3.296 loader from verified sources on Focal. Both libraries import at most GLIBC_2.29.
- Ran the default release binary as a native Wayland client in a nested Weston 8 session with `DISPLAY` unset. It recovered from an incompatible system adapter using the rebuilt private driver, skipped the X11 EGL path and visibly rendered both English and Chinese Markdown.
- Both optimized packages contained the same executable code and the expected 29 MarkNice files and examples. The RPM was built and its contents inspected. The Arch payload extraction was checked separately. Neither payload includes the DEB's private driver.
- ShellCheck, Bash syntax checks, actionlint, Rust formatting including the modified GPUI files, whitespace checks and strict OpenSpec validation passed.

## Remaining coverage

The local runs do not cover hosted GitHub Actions, the Ubuntu 22.04 firejail job, installation on Arch or Kylin, native Linux hardware outside virtualization or macOS.
