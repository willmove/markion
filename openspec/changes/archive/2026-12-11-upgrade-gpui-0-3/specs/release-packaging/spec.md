## MODIFIED Requirements

### Requirement: Per-platform native release builds via CI matrix
The project SHALL provide a GitHub Actions workflow that builds a release binary for each supported desktop platform on its native runner. GPUI's platform implementations use Direct3D 11 on Windows, wgpu with Vulkan or OpenGL on Linux under X11 and Wayland, and Metal on macOS. The matrix SHALL cover Windows x86_64, Linux x86_64, and macOS arm64. Each job SHALL produce the binary with `cargo build --release --target <triple>`.

#### Scenario: All three platforms build on every push
- **WHEN** a commit is pushed to `main` or a pull request opens
- **THEN** jobs for Linux, macOS, and Windows compile the release binaries on native runners

#### Scenario: Linux job installs the native dependencies gpui needs
- **WHEN** the Linux build job runs
- **THEN** it installs the native development tools and the Wayland, X11, Vulkan, xkbcommon, fontconfig, GLib, OpenSSL, and ALSA development packages listed in the workflow

#### Scenario: Build caches keep repeat runs affordable
- **WHEN** a subsequent build job runs on the same target
- **THEN** it restores the Cargo registry, Git dependencies, and build caches

### Requirement: Linux AppImage SHALL start without a host Vulkan driver
The Linux x86_64 AppImage SHALL contain a software Vulkan implementation and a Vulkan loader, built for the same C-library baseline as the application. When the system graphics stack cannot initialize Markion's renderer, the AppImage SHALL retry on the bundled software Vulkan implementation and show a usable main window without user configuration or extra packages.

#### Scenario: Host without any Vulkan driver opens a window
- **WHEN** the AppImage is launched on X11 with the Vulkan backend selected and no host Vulkan driver or GPU
- **THEN** the main Markion window appears and renders its content
- **AND** the diagnostic log records that the bundled software Vulkan driver is in use

#### Scenario: Host without a Vulkan loader still starts
- **WHEN** the AppImage is launched on a host with neither a Vulkan loader nor a Vulkan driver and no usable OpenGL adapter
- **THEN** Markion starts on the bundled loader and software driver and shows its main window

#### Scenario: Bundled stack does not raise the C-library baseline
- **WHEN** the release pipeline assembles the AppImage
- **THEN** no bundled software-Vulkan file requires a newer glibc symbol version than the application binary itself

### Requirement: Hardware Vulkan SHALL stay preferred over the bundled software driver
The AppImage SHALL try the system graphics configuration first and SHALL retry with the Vulkan backend and bundled software Vulkan stack only after initialization of the system renderer fails, at most once per launch. Users SHALL be able to force the bundled stack or disable the fallback through a documented environment variable.

#### Scenario: Working GPU driver keeps hardware rendering
- **WHEN** the AppImage starts with a usable system Vulkan or OpenGL adapter
- **THEN** Markion renders through the system graphics stack

#### Scenario: User forces or disables the software fallback
- **WHEN** the AppImage is launched with `MARKION_SOFTWARE_VULKAN=1`
- **THEN** Markion uses the bundled software stack on the first attempt
- **AND** when launched with `MARKION_SOFTWARE_VULKAN=0`, a host initialization failure is reported without a retry

#### Scenario: Fallback failure is reported, not retried forever
- **WHEN** renderer initialization also fails on the bundled software stack
- **THEN** Markion reports the renderer failure with remediation guidance and exits with a non-zero status without restarting again

### Requirement: Release pipeline SHALL verify that the AppImage opens a window without a GPU
Before a Linux AppImage is published, the release workflow SHALL launch it with Xvfb, a window manager, and `firejail --appimage` on Ubuntu 22.04 without a host Vulkan driver. The smoke test SHALL select Vulkan to exercise the bundled fallback and verify that the diagnostic log reports its use and that a visible Markion window appears while the process is running. The AppImage SHALL retain its world-readable permissions and its updater signature SHALL be computed over the final file containing the bundled stack.

#### Scenario: Catalog-equivalent launch succeeds
- **WHEN** the Linux build job has produced the AppImage
- **THEN** the smoke job confirms the use of bundled software Vulkan, finds a visible Markion window, and uploads a non-blank screenshot

#### Scenario: Regression blocks publication
- **WHEN** the launched AppImage exits early, shows no visible window, or does not start with bundled software Vulkan
- **THEN** the smoke job fails and no GitHub Release is published for that run

#### Scenario: Bundling keeps permissions and signatures valid
- **WHEN** the software Vulkan stack is added to the AppImage
- **THEN** AppRun, the application binary and every directory remain world-executable and every file world-readable
- **AND** the tagged-release `.sig` file and `update.json` entry are produced from that final AppImage

### Requirement: Pacman installations recover from Vulkan startup failures
The pacman package SHALL install the Arch Lavapipe software Vulkan dependency and route both the desktop entry and terminal command through the same launcher. By default, the launcher SHALL try the system graphics configuration first. If the renderer fails to initialize or the process segfaults during renderer startup before opening its first window, the launcher SHALL retry once with the Vulkan backend, Lavapipe, and implicit Vulkan layers disabled for that process. The launcher SHALL preserve arguments and respect a user request to force or disable software Vulkan. The Arch packaging gate SHALL verify retry behavior and the installed application's ability to show a window after an initial renderer failure.

#### Scenario: Working hardware opens a window on the first launch
- **WHEN** the system graphics stack opens the first Markion window
- **THEN** the original process continues with its system graphics configuration

#### Scenario: Renderer startup segfaults on a cloud desktop
- **WHEN** the process segfaults during renderer initialization before Markion opens its first window
- **THEN** the launcher starts exactly one retry with the Vulkan backend and Lavapipe, with implicit Vulkan layers disabled
- **AND** the renderer retry receives the original document and command-line arguments

#### Scenario: Renderer startup reports a recoverable error
- **WHEN** Markion reports that its initial renderer cannot start
- **THEN** the installed launcher opens Markion using the software Vulkan driver
- **AND** a failure of the software launch exits without a further retry

#### Scenario: A running application later crashes
- **WHEN** the process crashes after its first window has opened
- **THEN** the launcher preserves the failure status without starting another application process
