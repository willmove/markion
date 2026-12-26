## Context

The Linux job uses an Ubuntu 20.04 container for the application and private Vulkan stack, then host tools for RPM and an Arch container for pacman. The implemented system-package updater and mirror repair from `support-macos-and-linux-package-updates` extend the archived spec. Keep their behavior and add independent ARM64 requirements.

## Goals / Non-Goals

Use the same release build and startup checks across CPU architectures. Keep the current Arch installation gate on x86_64. No data migration or public release is required.

## Decisions

- Use a native Ubuntu ARM runner and Focal container. Cross-compilation alone cannot exercise the AppImage tooling, package installation or GPUI launch. Check the native CPU against the requested target and isolate Vulkan caches.
- Use Debian's `arm64` and GNU/RPM/AppImage `aarch64` names. Check ELF machine types and package headers independently. Build Lavapipe for the native CPU and select its matching manifest at startup. The renderer still tries system graphics then retries once with the private stack. No document cache changes.
- Keep the existing x86_64 catalog smoke environment. Use Ubuntu's native firejail for ARM64 to avoid running x86_64 Alpine binaries.
- Extend the existing updater maps with architecture-qualified keys. Treat a missing matching entry as an update failure with manual recovery. Keep all pre-ARM64 filenames stable. Require new assets for tags while allowing mirror repairs to use the actual historical set.

## Risks / Trade-offs

- Native ARM runner and third-party tool availability can block a release. Run the packaging and launch gates on branches and pull requests.
- Wrong-architecture caches or mislabeled packages can silently pass filename checks. Verify metadata and ELF payloads before upload and test format selection with both architectures in a single release.
- Older clients must still parse the manifest. Keep system packages outside the platform map and test the existing client parser.
