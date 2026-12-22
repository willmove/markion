## Context

The release workflow builds on Ubuntu 22.04. The dynamic loader checks versioned symbols before Rust can initialize the application log or retry rendering. Existing AppImage fallback support already resolves a private Vulkan stack relative to the executable. Earlier local experiments used Ubuntu under Xvfb and left the Kylin desktop untested.

## Goals / Non-Goals

Support the requested Kylin release on x86_64 and preserve normal startup on newer desktops. Keep the system loader, host drivers and package manager intact. No editor state, preference or file format migration is needed.

## Decisions

- Build the application and its private libraries against glibc 2.31. Check imports on the final package contents including the AppImage launcher. Changing the DEB metadata alone cannot satisfy missing symbol versions.
- Reuse the process-local Vulkan retry for both packages. Keep host adapters first, isolate private libraries to the retry and retain the original arguments. Check older X11 surface and device negotiation separately from the loader on the target VM. Only change renderer behavior where the evidence requires it.
- Compare the published binary, a baseline-compatible binary and the rebuilt packages with clean profiles. Require a rendered document and a saved edit. A running process can still display a black window.
- Startup selects the graphics device and surface before the first frame. The existing per-version document cache, shared derived state, highlighter and text handles feed the same paint path.

## Risks / Trade-offs

- A private driver increases package size. Share its build cache and exclude it from formats with separate driver policies.
- Older build tools and graphics drivers may differ from newer ones. Keep the existing Ubuntu 22.04 smoke test and run a second compatibility check at the minimum baseline.
- Software rendering can be slower. Keep it opt-in or limited to incompatible system configurations.
