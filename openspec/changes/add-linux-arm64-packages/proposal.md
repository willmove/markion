## Why

Linux releases currently provide only x86_64 packages. ARM64 desktop users need native binaries, compatible graphics libraries and updates for their architecture.

## What Changes

- Build and verify Linux ARM64 DEB, RPM and AppImage artifacts on a native runner alongside the existing x86_64 job.
- Preserve the glibc 2.31 baseline, packaged resources and software Vulkan fallback on ARM64 DEB and AppImage.
- Sign, publish and mirror ARM64 packages with distinct update keys. Choose matching downloads in Markion and preserve historical mirror repair.
- Document package selection and release checks.

Non-goals include ARM32, Windows ARM64, Arch Linux ARM packaging, changing public tags and publishing a new version.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-packaging` gains Linux ARM64 artifacts, release verification and architecture-aware updates.

## Impact

The release workflow, Linux packaging and verification scripts, renderer startup, updater, release procedure and download documentation change. Existing x86_64 assets and update identifiers stay stable. No change to document state, Markdown caches or workspace dependencies.
