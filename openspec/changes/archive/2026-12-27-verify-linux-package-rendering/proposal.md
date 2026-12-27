## Why

Ubuntu 22.04 launch tests cover the installed DEB. A valid RPM file list or AppImage extraction cannot establish that the packaged editor displays the document.

## What Changes

Run the existing automatic renderer checks against the native DEB installation, RPM payload and AppImage payload on Ubuntu 22.04. Print the architecture, tested path and selected adapter. Preserve the separate AppImage launcher test.

Non-goals include changing editor behavior, installing RPMs on Ubuntu or publishing a version.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-packaging` expands native Linux package rendering verification.

## Impact

Only the Linux verification workflow and test script change. Per-document Markdown caching and application code remain unchanged.
