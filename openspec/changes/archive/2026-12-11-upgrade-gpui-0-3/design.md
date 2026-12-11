## Context

Markion's 0.2.2 snapshot includes changes in both GPUI core and its native backends. GPUI 0.3.0 separates those backends into platform crates and opens windows via an asynchronous task. The new Linux backend can select Vulkan or OpenGL through wgpu.

## Goals / Non-Goals

Use the standalone release on all existing desktop targets and carry forward the established input, rendering, and native window behavior. The initial accessibility pass covers the visible mode switcher and document tabs.

## Decisions

- Use the 0.3.0 crates.io release and retain source overrides only for crates that still need Markion behavior. Record the published source and patch inventory together. Use upstream implementations where they cover an existing patch.
- Await the native window task before installing observers, releasing pending external opens, or recording renderer readiness. Handle window creation errors through the existing startup alert and software-rendering retry path.
- Add accessibility through the GPUI elements that already own the click handlers. Use localized names, stable control IDs, and active state on the existing views.
- The desktop layers consume versioned document state through the existing view and shaping caches. The new GPUI APIs operate on the resulting elements and native window handles.

## Risks / Trade-offs

- X11/Wayland, AppKit, and Win32 implement similar contracts differently. Keep the required compatibility patches at the backend boundary and validate each available platform with its own tools.
- GPUI exposes accessibility metadata only for participating elements. Verify the named controls and describe that scope in project documentation.
- The renderer change affects startup failures and packaging. Keep software Vulkan available for the existing Linux launchers and check the current dependency and startup requirements.

## Migration Plan

Update the dependency graph and platform source overrides together, then port the app and tests, update documentation, and verify the locked build and workspace suite.
