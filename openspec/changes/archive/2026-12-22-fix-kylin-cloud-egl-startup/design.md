## Context

The Wuying log reaches the first software OpenGL adapter. The XCB presentation check rejects its empty format list. EGL initialization for X11 then terminates the process. The user reproduced this with only Mesa enabled, software OpenGL forced and Vulkan excluded. A Rust panic handler cannot recover from this native fault.

## Goals / Non-Goals

Keep native window presentation working for CPU and hardware adapters. Preserve normal hardware rendering and the existing package retry policy. Avoid machine-name detection and global environment changes.

## Decisions

- The local Mesa 20.0 reproduction also fails when selecting X11 EGL first. A minimal test isolated the combination of a null native display and a non-null, terminator-only attribute list passed by wgpu. A live Xlib connection succeeds with those same attributes. This removes the need for a secondary offscreen renderer and its CPU readback cost.
- A second minimal probe succeeded with EGL_DEFAULT_DISPLAY and an explicit EGL_PLATFORM_X11_SCREEN_EXT. Pass the original XCB screen already supplied by GPUI in the Xlib display handle. This avoids adding a second X connection, FFI ownership or an Xlib dependency. The GL-only retry keeps the original XCB window ID, shared context and event connection.
- On old Linux desktop GLSL, use the actual shader target to qualify the storage and compute extensions in wgpu-hal. Naga cannot emit the required GLSL 430 features for GLSL 330. The compute capability also controls whether wgpu assigns texture units itself. A trace showed the glyph atlas on unit 1 while both samplers defaulted to unit 0. Qualifying both capabilities lets GPUI use its existing texture path and keeps validation enabled.
- Use the desktop single-buffer selector for the default framebuffer on pre-4.0 desktop GL. Mesa 20 rejects the plural call with GL_BACK. Keep OpenGL ES unchanged. Carry the changes in the pinned crate alongside the existing vendor overrides. This avoids process-wide Mesa overrides, a re-exec and changes to drivers inherited by other applications.

## Risks / Trade-offs

- Carry a small diff against a vendored graphics crate. Recheck whether upstream resolves these issues on upgrades. Verify normal exit and reuse with newer drivers and distinguish local Mesa 20.0 testing from Wuying evidence.
