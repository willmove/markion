## Why

The Windows native alpha test sometimes crashes after sampling the expected colors. The saved trace reaches the AccessKit focus callback during thread-local destruction. A successful pixel check should also demonstrate clean native shutdown.

## What Changes

- Make the test close its GPUI window and verify that native destruction finishes before the event loop stops.
- Keep the window visible, the accessibility provider active when requested and all existing pixel assertions intact.
- Verify repeatability in both compositor modes with normal Cargo runs and retain the failed attempts.

Non-goals include changing application behavior, desktop themes, the vendored toolkit, version numbers or publishing.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `chrome-platform` — require clean shutdown in native Windows backdrop verification.

## Impact

Windows-only test code, regression evidence and the local candidate handoff. No changes to Markdown caches, user data or production rendering.
