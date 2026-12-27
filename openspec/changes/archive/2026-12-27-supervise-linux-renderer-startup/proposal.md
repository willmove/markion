## Why

A Linux desktop can advertise an unusable display server or graphics adapter. A driver crash, hang or failure to present the first frame can leave users with no editor even when another path works. The current wgpu implementation postdates the migration plan in `harden-linux-gpu-init`.

## What Changes

- Phase 1 makes initial presentation observable, handles display failures separately from renderer failures and bounds frame and lost-device recovery.
- Phase 2 supervises real Linux launches, chooses a working display and renderer automatically and remembers verified successful paths. Keep launch intent, single-instance behavior, explicit overrides and diagnostic output.
- Exercise fault recovery, software graphics, Wayland and X11 on Linux. Preserve hardware preference on healthy desktops.
- Non-goals include a new CPU rasterizer, a GPUI Kit migration, global driver changes and automatic relaunch of live editing sessions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release-packaging` gains supervised Linux renderer selection, verified startup and recovery for the shipped desktop app.

## Impact

Linux application bootstrap, vendored GPUI platform and wgpu rendering, Linux package verification, and troubleshooting documentation. No new dependency from workspace libraries to GPUI. Document versions, shared Markdown state, syntax caches and text handles remain unchanged.
