## 1. X11 XIM InputContext and focus lifecycle fix

- [x] 1.1 Update `XimHandler` in `vendor/gpui/crates/gpui_platform_linux/src/linux/x11/xim_handler.rs` to track handshake readiness, active IC window, in-flight IC creation, focus state, and pending spot location; emit `set_focus`, `unset_focus`, and `destroy_ic` cleanly without creating `ClientWindow = 0` or duplicate ICs.
- [x] 1.2 Update `X11Client` / `X11ClientStatePtr` in `vendor/gpui/crates/gpui_platform_linux/src/linux/x11/client.rs` so `FocusIn` reuses the window's IC (`SetIcValues(SpotLocation)` then `SetIcFocus`), `FocusOut` sends `ResetIc` then `UnsetIcFocus`, `XinputButtonPress` keeps `reset_ic` without unfocusing, `update_ime_position` guards unconnected ICs, and `drop_window` destroys owned/in-flight ICs; document the override in `vendor/gpui/MARKION_PATCH.md`.
- [x] 1.3 Add unit tests in `vendor/gpui/crates/gpui_platform_linux/src/linux/x11/xim_handler.rs` (6 lifecycle tests) and cross-platform contract test in `src/app/tests.rs` covering handshake ordering, repeated FocusIn/FocusOut IC reuse, `reset_ic`→`unset_focus` and `set_ic_values`→`set_focus` ordering, in-flight deduplication, same-process window switch, and window disposal cleanup.

## 2. Prevent future IME QA false positives and update v0.7.6 preflight records

- [x] 2.1 Update `docs/testing/cases/editing.md` (E05) and `docs/testing/codex-runbook.md` / `docs/testing/human-runbook.md` to require recording host IME sharing/reset configuration, checking visible candidate panel state before asserting key outcomes, and comparing cross-window IME behavior against native GTK/Qt controls before classifying as a Markion P0 defect.
- [x] 2.2 Update `docs/verification/release-v0.7.6-preflight.md` and `docs/verification/release-v0.7.6/8af60ff/linux-uos-x11-lnx-076-02-04.md` to record the UOS X11 cross-toolkit investigation (GTK3/Qt6/xterm/Markion), reclassify LNX-076-07 as OS/IME behavior (non-blocking), and record local real-machine verification of the XIM focus/IC lifecycle fix.

## 3. Verification and archive

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo clippy -p gpui_platform_linux --tests`, `cargo clippy --workspace`, `cargo test -p gpui_platform_linux` (71 passed, 0 failed), `cargo test --workspace` (2,594 passed, 0 failed, 5 ignored), `cargo run -p wechat-workspace --bin verify-bundle -- assets/marknice-workspace` (29 files verified), and live UOS 25 X11 real-machine verification confirming 1 reused IC per Markion process (0 leaks, 0 leftovers on exit), immediate `focus:0`/`focus:1` handoff, immediate candidate panel follow to B (`(92, 263)` → `(832, 263)`) across `windowactivate`/click/`Alt+Tab`, and E05 Visual/Source Chinese input/undo/redo/cancel integrity.
- [x] 3.2 Run `openspec validate fix-x11-xim-focus-lifecycle --strict --no-interactive`, archive the change cleanly, and verify strict OpenSpec validation after syncing specs.
