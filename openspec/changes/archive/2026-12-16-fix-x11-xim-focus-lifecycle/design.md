## Context

The vendored GPUI X11 backend (`vendor/gpui/crates/gpui_platform_linux/src/linux/x11/client.rs` and `xim_handler.rs`) talks to XIM servers via `zed-xim`. Previously:
- `XimHandler::handle_get_im_values` immediately called `create_ic` with `self.window` even when no window had focused (`ClientWindow = 0`), creating an orphaned unnamed IC.
- `X11Client::enable_ime` called `create_ic` unconditionally on every `FocusIn` without destroying prior ICs or calling `set_focus`, leaking ICs across `Alt+Tab` and focus switches and leaving Fcitx5 unaware of focus changes until the next forwarded keystroke.
- `X11Client::reset_ime` on `FocusOut` called `reset_ic` without calling `unset_focus`, so Fcitx5 retained `focus:1` on unfocused Markion windows.
- `X11ClientStatePtr::drop_window` never destroyed an active XIM IC.

## Goals / Non-Goals

**Goals** — Maintain at most one valid XIM InputContext bound to a real X11 window per client connection, emit spec-compliant `SetIcValues(SpotLocation)` → `SetIcFocus` on focus-in and `ResetIc` → `UnsetIcFocus` on focus-out, destroy stale ICs on window switch or window drop, and keep `XimHandler` state transitions unit-testable without an X server.

**Non-Goals** — Modifying application-layer document/editor state, suppressing OS-level IME commits, altering Fcitx5/Sogou settings, or changing per-version Markdown caches.

## Decisions

- **Single active IC tracked in `XimHandler`**: Track `im_ready`, `ic_window: Option<xproto::Window>`, `creating_window: Option<xproto::Window>`, `discard_creating_ic: bool`, `focused: bool`, `desired_focus_window: Option<xproto::Window>`, and `desired_spot: Option<xim::Point>`.
  - Data flow: `FocusIn(W)` → `X11Client::enable_ime` updates `desired_focus_window`/`desired_spot`; if `ic_window == Some(W)`, it sends `SetIcValues(SpotLocation)` (when geometry is known) followed by `SetIcFocus` without calling `create_ic`. If `im_ready` and no IC exists for `W` (or another window owns the IC), it destroys any prior IC first and issues a single `CreateIc` for `W`.
  - When `CreateIcReply` arrives in `handle_create_ic`, if the creating window was dropped (`discard_creating_ic`) or focus already moved to a different window, it immediately calls `destroy_ic` (and starts creating for the newly desired window if needed). Otherwise it records `ic_id`/`ic_window`, applies any updated `desired_spot`, and calls `set_focus` only if `desired_focus_window == ic_window`.
  - `FocusOut(W)` → `X11Client::unfocus_ime(W)` clears `composing` and `desired_focus_window` (if matching `W`); if `ic_window == Some(W)`, it calls `reset_ic` first (while the IC still has focus in Fcitx5, since `fcitx::InputContext::reset()` ignores unfocused ICs) and then `unset_focus`. In-window pointer presses continue to call `reset_ime()` (`reset_ic` only) without releasing XIM focus.
  - `drop_window(W)` → unfocuses and calls `destroy_ic` when `ic_window == Some(W)`, or sets `discard_creating_ic = true` when `creating_window == Some(W)`.
  - `update_ime_position` updates `desired_spot` always and only calls `set_ic_values` when `connected` and `ic_window == keyboard_focused_window`.
  - `xim_handle_event` forwards keys only when `connected && ic_window == Some(event.event)` (ensuring `set_focus` is asserted if needed) and preserves pre-key `SpotLocation` refresh for popup-only IMEs; otherwise it falls back to `handle_event`.
- **Caching / versioning impact**: None. All changes live in the X11 platform layer below `PlatformInput` / `PlatformWindow`; Markdown derived caches, text handles, and undo history are unaffected.

## Risks / Trade-offs

- **Async `CreateIcReply` race during rapid window switching**: Guarded by `creating_window`, `discard_creating_ic`, and `desired_focus_window` checks in `handle_create_ic` so duplicate or orphaned ICs are immediately destroyed and never receive stale focus.
- **Startup before first `FocusIn`**: Deferring `create_ic` until both `im_ready` and a real window exist avoids creating `ClientWindow = 0` ICs; keys arriving before `CreateIcReply` fall back cleanly to `handle_event`.
- **QA verification hygiene**: Updating `docs/testing/cases/editing.md` and the runbooks ensures future Linux X11 IME verification tests cross-window focus behavior against native GTK/Qt controls under the host IME configuration before flagging wrong-target P0 defects.
