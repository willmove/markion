## Why

GPUI 0.3.0 is the first stable release from the standalone upstream repository. Updating the desktop framework brings in its native platform split, Linux wgpu renderer, and accessibility APIs while keeping the platform fixes already shipped in Markion.

## What Changes

- Resolve GPUI and its native platform crates from the standalone 0.3.0 release and use the platform application and asynchronous window APIs.
- Retain the Markion patches that still matter for international input, HTML clipboard interoperability, text and scrolling, and native window behavior. Retire patches covered by the release.
- Preserve the packaged Linux software Vulkan retry and keep verification independent of OpenGL availability.
- Use GPUI's accessibility roles, localized labels, and selection state for the desktop view controls and document tabs.
- Update the READMEs and contributor setup and troubleshooting docs with the upstream links and platform build details.

## Capabilities

### New Capabilities

### Modified Capabilities

- `chrome-platform` gains accessible desktop view controls and document tabs.
- `crate-architecture` describes the standalone GPUI integration and how platform compatibility patches are carried.
- `release-packaging` covers the Linux wgpu backend and verification of the software Vulkan retry.

## Impact

The change updates the root Cargo manifest, lockfile, desktop bootstrap, rendering and native platform adapters, tests, and developer documentation.
