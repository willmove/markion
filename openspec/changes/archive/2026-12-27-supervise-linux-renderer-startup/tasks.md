## 1. First frame and display compatibility

- [x] 1.1 Expose Linux graphics phases and first submitted frames from the platform. Check X11 and Wayland builds and first-frame behavior.
- [x] 1.2 Bound consecutive failures and restore software-only devices. Verify retry decisions and transient redraws.

## 2. Supervised startup

- [x] 2.1 Plan finite display and renderer choices, honoring package and user constraints. Unit-test fallback order and overrides.
- [x] 2.2 Isolate launch attempts and propagate arguments, readiness, failures and exit status. Test signals, stalls, non-graphics exits and post-ready behavior.
- [x] 2.3 Remember valid successful choices and provide diagnostics. Test invalidation, corrupt cache, and display-free diagnostics.

## 3. Verification

- [x] 3.1 Add native Linux regression checks and update documentation. Exercise automatic fallback, X11, Wayland and software rendering on Linux.
- [x] 3.2 Run workspace tests, format checks, script and OpenSpec validation. Record results and hardware limitations.
