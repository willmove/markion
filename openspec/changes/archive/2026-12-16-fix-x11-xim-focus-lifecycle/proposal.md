## Why

Investigating LNX-076-07 on UOS 25 X11 (Fcitx5 5.1.12 + Sogou 10.0.10.0) confirmed through native GTK3 (`fcitx5-frontend-gtk3`), UOS native Qt6 (`deepin-terminal` / `fcitx5-frontend-qt6`), and `xterm` controls that retaining uncommitted Pinyin across windows and committing raw letters on `Enter` is standard OS/IME behavior under `ShareInputState = All` and `resetStateWhenFocusIn = No`. However, live `fcitx5 DebugInfo` inspection uncovered a genuine X11 XIM lifecycle defect in the vendored GPUI client: every `FocusIn` calls `create_ic` without destroying the previous InputContext (leaking XIM ICs in the IM server) and never calls `set_focus`, while `FocusOut` calls `reset_ic` without calling `unset_focus`, leaving unfocused Markion windows marked focused in Fcitx5 and preventing candidate popups from immediately following focus changes.

## What Changes

- Reuse a single valid XIM InputContext per focused X11 window instead of creating a new IC on every `FocusIn` or creating a placeholder IC with `ClientWindow = 0` before any window focuses.
- Explicitly synchronize XIM focus transitions: update `SpotLocation` and call `set_focus` on `FocusIn` (and upon `CreateIcReply` when the window is still focused), call `reset_ic` before `unset_focus` on `FocusOut`, and call `destroy_ic` when switching IC ownership to another window in the same process or dropping a window.
- Add unit tests for the XIM handler state machine covering handshake ordering, IC reuse across focus cycles, focus/unfocus ordering, same-process window switching, and window disposal.
- Update Linux IME acceptance documentation (`docs/testing/cases/editing.md` and runbooks) to require native toolkit controls and visible IME state verification before classifying cross-window IME commits as Markion defects, and update v0.7.6 preflight verification records to reclassify LNX-076-07 with the cross-toolkit evidence and fix verification.

Non-goals include overriding desktop IME preferences (`ShareInputState`, `resetStateWhenFocusIn`), suppressing legitimate XIM commits in application code, changing Wayland/macOS/Windows input handling, or altering version numbers and release automation.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `markdown-editing` — X11 XIM InputContext lifecycle and focus synchronization.

## Impact

Changes are confined to the vendored GPUI X11 client (`vendor/gpui/crates/gpui_platform_linux/src/linux/x11/`), `vendor/gpui/MARKION_PATCH.md`, Linux IME testing guidance under `docs/testing/`, and v0.7.6 preflight verification records under `docs/verification/`. Per-version Markdown state, text handles, syntax highlighting caches, and GPUI-free member crates under `crates/*` remain untouched.
