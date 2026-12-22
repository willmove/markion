## Why

Users report that Markion does not open on Kylin Desktop V10 SP1 2303. The existing Linux smoke test runs on Ubuntu 22.04 and cannot detect loader failures on an older desktop or a window that opens without painting its contents.

## What Changes

- Make the amd64 DEB and x86_64 AppImage runnable with glibc 2.31 and verify the required symbol versions in the shipped files.
- Recover from incompatible graphics initialization on older X11 desktops while keeping supported hardware and explicit backend choices working.
- Check the original and rebuilt packages in the same Kylin VMware session. Verify actual Markdown rendering and a saved edit.

Non-goals include replacing system libraries, changing user preferences, changing update trust or publishing a release.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-packaging` — cover Kylin-compatible Linux packages, graphics startup and verification on an older runtime.

## Impact

Linux release builds, runtime dependencies, graphics startup, related tests and troubleshooting documentation. Document versioning, shared Markdown caches and UI behavior on other platforms stay unchanged.
