## Why

A locally compiled Markion on Kylin V10 23.03 in an Alibaba Cloud Wuying session sees no Vulkan device. Its only OpenGL adapter is llvmpipe. After the XCB surface fails, the X11 EGL retry receives SIGSEGV before Rust can report an error or start the packaged fallback.

## What Changes

- Provide a safe X11 startup path for CPU-only cloud desktops using the host Mesa driver, including standalone Cargo builds.
- Preserve normal graphics selection, document arguments and explicit user settings. Keep renderer recovery bounded.
- Exercise the failing path and working configurations in automated checks and document field diagnostics.

Non-goals include changing distribution graphics configuration, relaxing device limits or requiring a private Vulkan installation for source builds.

## Capabilities

### New Capabilities

### Modified Capabilities

- `release-packaging` covers startup of standalone Linux builds as well as packaged applications on CPU-only X11 desktops.

## Impact

Linux startup and renderer selection, the compatibility tests and troubleshooting guide. Per-version Markdown state, text handles, syntax highlighting and document storage stay unchanged.
