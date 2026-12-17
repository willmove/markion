## 1. Startup routing bounds

- [x] 1.1 Acquire the external-open registry lock with a bounded wait and fall back to a normal local launch without forwarding when it cannot be acquired in time.
- [x] 1.2 Bound `forward()` to a small number of newest endpoint descriptors with a short loopback connect timeout.
- [x] 1.3 Add unit tests for the lock-timeout fallback and for bounded handoff attempts.

## 2. HTML table span bounds

- [x] 2.1 Clamp parsed `rowspan`/`colspan` to the supported maximum and keep grid placement arithmetic free of overflow.
- [x] 2.2 Keep rendered grid-line placement inside positive bounded lines for any declared span.
- [x] 2.3 Add unit tests for out-of-range, integer-limit, and renderer-line spans.

## 3. Verification

- [x] 3.1 Run the root-package suite (`cargo test`) and the workspace suite (`cargo test --workspace`).
- [x] 3.2 Re-run the real-application startup and table cases and record the outcome.
