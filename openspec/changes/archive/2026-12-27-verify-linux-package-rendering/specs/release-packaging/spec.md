## ADDED Requirements

### Requirement: Ubuntu rendering checks for native Linux packages

Linux build jobs SHALL run automatic rendering checks on Ubuntu 22.04 for the installed DEB and the executables extracted from the RPM and AppImage on the corresponding native architecture.

#### Scenario: Checking the three ARM64 editors
- **WHEN** the native Linux ARM64 build produces all three packages
- **THEN** each packaged editor opens a test document with non-blank X11 content and submits a Wayland frame in a separate session
- **AND** an unsuccessful rendering check fails the build before upload
- **AND** the AppImage launcher still runs separately without a host Vulkan driver
