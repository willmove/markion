## Context

The application already uses GPUI 0.3, wgpu and an X11 EGL retry. A configured surface can still fail to present. Wayland selection precedes X11 and a driver can crash outside the Rust unwind boundary. Arch already has a packaging wrapper. Direct application launches must work without that wrapper.

## Goals / Non-Goals

Run the real editor window once on a healthy desktop. Limit fallbacks to the initial graphics phase. No background polling after startup, no hardware model allowlist, no second document model, and no desktop-wide environment changes.

## Decisions

1. Relay display connection, renderer creation and actual wgpu presentation outcomes from the Linux platform. Frame submission is the readiness boundary. A Rust panic matcher alone misses signals, hangs and dropped frames. Distinguish transient surface acquisition from persistent rendering errors. Bound consecutive failures without a fatal panic. Permit recovery on software-only devices.
2. Start a small Linux parent before GPUI. Launch the same executable with unchanged arguments, cwd and activation state. Use a private per-attempt channel for progress. Arm deadlines only during graphics work, stop monitoring on first presentation and wait for the editor exit status. Termination of the parent must not leave an orphan. Never replay a forwarded invocation, cancellation, unrelated failure or post-ready crash. Keep a direct-start path when supervision is unavailable.
3. Select Wayland when available and allow X11 when advertised. On an unreachable display skip renderer variants for that connection. Within a viable display use native wgpu selection, isolated alternatives and software drivers according to availability. Restrict explicit overrides, try a private stack at most once and retain pacman's system Lavapipe contract. Limit attempts by a finite plan.
4. Store only an automatically successful candidate and environment fingerprint with bounded lifetime. Key on build, architecture, desktop, GPU and driver state. Treat missing, stale or corrupt data as a cache miss. Retry the normal plan after cached failure. A diagnostic command describes capabilities without opening files. Render decisions never touch per-version Markdown state or run on the typing path.

## Risks / Trade-offs

- Startup latency and driver hangs → avoid synthetic probe windows, cap graphics deadlines and prefer proven configurations.
- A successful queue submission cannot prove visible pixels → inspect actual text and screenshots in integration tests. Do not inspect user pixels at runtime.
- Driver faults during editing → allow in-process recovery without automatic restarts after presentation.
- Session-specific display sockets and app relaunches → keep routing identity stable and consume internal launch markers before normal editor work.

## Migration Plan

Ship the Linux guard with the application and add native CI checks on both Linux targets. Existing software override variables remain supported. Rolling back the executable ignores the disposable cache.
