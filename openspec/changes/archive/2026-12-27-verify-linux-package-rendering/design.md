## Context

The RPM is built after the DEB and excludes the private Vulkan stack. Its editor must be launched from the RPM extraction directory.

## Goals / Non-Goals

Check all three final native Linux payloads. Preserve the glibc baseline, AppImage entry point test and metadata checks.

## Decisions

Run the Ubuntu 22.04 container after RPM creation. Install the DEB and unpack the other formats into separate directories. Give each executable its own X server, temporary home, startup cache and document. Verify X11 pixels and Wayland submission on the native runner. Keep the AppImage entry point under its existing Firejail check.

## Risks / Trade-offs

The RPM test uses Ubuntu libraries. It covers rendering and package layout and leaves distribution-specific dependency installation to testing on an RPM host.
