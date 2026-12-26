## ADDED Requirements

### Requirement: Native Linux ARM64 packages

The release matrix SHALL build and verify Linux ARM64 on native hardware for main, pull requests and release tags. It SHALL produce `markion_<version>_arm64.deb`, `markion_<version>_aarch64.rpm` and `markion_<version>_aarch64.AppImage` with matching package metadata, binaries, desktop entries and offline resources. Existing x86_64 packages including pacman SHALL remain available.

#### Scenario: ARM64 artifacts pass verification
- **WHEN** the ARM64 Linux job packages Markion
- **THEN** the DEB and AppImage open a document on glibc 2.31, including when using native bundled software Vulkan
- **AND** the RPM contains the ARM64 application and resources with system graphics dependencies
- **AND** a wrong architecture, incompatible glibc import, missing resource or failed launch blocks publication

### Requirement: Linux ARM64 distribution and updates

Each new tagged release SHALL sign and verify all three final ARM64 packages and publish them and their signatures on GitHub and the OSS mirror. Both update manifests SHALL include `linux-aarch64` for AppImage and system package keys `linux-aarch64-deb` and `linux-aarch64-rpm` with matching URLs, formats and signatures. Existing architecture keys SHALL retain their meanings.

#### Scenario: ARM64 update or manual download
- **WHEN** an ARM64 AppImage, DEB or RPM installation discovers an update
- **THEN** the eligible signed path and manual download select the matching architecture and format
- **AND** system-package installation requires ownership, available installation tools, explicit confirmation and clean documents
- **AND** a missing ARM64 asset or unsupported package manager never causes installation of an x86_64 package

#### Scenario: Mirror repair for a previous release
- **WHEN** a maintainer mirrors a release that predates ARM64 builds
- **THEN** the repair accepts the original package set without inventing ARM64 entries
- **AND** a new release requires the ARM64 packages, signatures, checksums and verified mirror URLs
