## MODIFIED Requirements

### Requirement: Each release build SHALL be packaged into a native installer
After a successful per-platform build, the workflow SHALL use `cargo-packager` (driven by `Packager.toml`) and the existing supplementary package builders to produce the platform-appropriate distributable formats: a Windows NSIS `.exe` installer (current-user install mode) plus a portable `.zip` archive, a macOS `.app` bundle plus `.dmg` disk image, and Linux `.deb`, `.rpm`, `.AppImage`, and pacman `.pkg.tar.zst` packages. The packager config SHALL specify the product name (`Markion`), bundle identifier (`dev.markion.app`), version, category, and generated platform icon files (`assets/markion.ico`, `assets/markion.icns`, and `assets/markion.png`). The Windows portable archive SHALL contain the application binary and the same bundled resource payload as the NSIS install layout under a single top-level folder so extraction does not scatter files. The pacman package SHALL contain the same Linux application and resource payload as the DEB/RPM packages, use the `x86_64` architecture, declare Arch-native runtime dependencies, and be named `markion-<version>-<release>-x86_64.pkg.tar.zst` using the conventional pacman name, version, release and architecture fields.

#### Scenario: Windows job produces an NSIS installer
- **WHEN** the Windows build job packages its binary
- **THEN** it emits a single NSIS `.exe` setup file that installs for the current user (no admin elevation required), creates Start Menu / Desktop shortcuts, and registers an Add/Remove-Programs entry
- **AND** it emits `markion_<version>_x64-portable.zip` containing a top-level portable folder with the application executable and the same resources the installer would place beside it

#### Scenario: macOS job produces an app bundle and disk image
- **WHEN** the macOS build job packages its binary
- **THEN** it emits a `.app` bundle and a `.dmg` disk image, both arm64 (Apple Silicon); the app icon is `assets/markion.icns`

#### Scenario: Linux job produces a deb and an AppImage
- **WHEN** the Linux build job packages its binary and validates the pacman output
- **THEN** it emits a `.deb` package (amd64), an `.rpm` package (x86_64), a portable `.AppImage`, and a `.pkg.tar.zst` package (x86_64)
- **AND** every package ships `markion.desktop` with the generated `assets/markion.png` icon and `StartupWMClass=markion`
- **AND** the pacman package can be inspected and installed by Arch Linux tooling without converting a foreign package at install time

#### Scenario: Ubuntu identifies the running Markion window
- **WHEN** Markion opens a window on Ubuntu 24.04 or 26.04 with its packaged desktop entry installed or integrated
- **THEN** the Wayland app ID or X11 window class matches `markion.desktop` so the dock can associate the running window with the Markion launcher and icon
