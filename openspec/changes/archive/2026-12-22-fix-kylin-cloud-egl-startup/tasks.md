## 1. Diagnose

- [x] 1.1 Compare the Wuying logs with a standalone build on X11 without Vulkan and document the failed surface selection.

## 2. Restore startup

- [x] 2.1 Verify live Xlib and explicit screen alternatives in the isolated Mesa 20.0 reproducer.
- [x] 2.2 Verify the explicit screen in Markion without an additional Xlib connection.
- [x] 2.3 Qualify storage and compute capabilities by the desktop GLSL target and verify glyph texture bindings and default framebuffer presentation.
- [x] 2.4 Verify rendering, resize, editing, save and reopen on the original X11 window with a standalone build.

## 3. Regression coverage

- [x] 3.1 Extend the minimum-runtime checks to catch this failure and verify explicit Vulkan selection, working native presentation and packaged recovery.
- [x] 3.2 Document the diagnostic, run workspace and formatting checks, and validate the OpenSpec change in strict mode.
