## ADDED Requirements

### Requirement: X11 XIM InputContext and focus lifecycle
The X11 client SHALL manage a valid XIM InputContext bound to a real X11 window without leaking contexts across focus transitions, and SHALL synchronize XIM focus state with X11 window focus changes.

#### Scenario: Repeated focus cycles reuse the window's InputContext
- **WHEN** a focused X11 window loses focus and regains focus repeatedly (for example via window activation, pointer click, or Alt+Tab)
- **THEN** the X11 client sends `ResetIc` followed by `UnsetIcFocus` on `FocusOut` without destroying the InputContext
- **AND** on `FocusIn` it reuses the existing InputContext, updates `SpotLocation` when caret geometry is available, and sends `SetIcFocus` without creating duplicate InputContexts

#### Scenario: Deferred InputContext creation avoids unnamed contexts
- **WHEN** the XIM handshake completes before any window has focus, or a window receives `FocusIn` before the XIM handshake completes
- **THEN** the X11 client does not create an InputContext for window `0` or with an uninitialized input method ID
- **AND** once both the XIM handshake is ready and a window holds focus, it creates one InputContext for that window and sends `SetIcFocus` upon receiving the creation reply

#### Scenario: Window disposal and same-process window switch clean up prior contexts
- **WHEN** focus moves to another X11 window in the same process or the window owning the InputContext is closed
- **THEN** the X11 client releases focus if held and sends `DestroyIc` for the previous window's InputContext so no orphaned InputContexts remain in the IM server
