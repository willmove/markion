## ADDED Requirements

### Requirement: X11 composition anchor at first input
The X11 client SHALL supply XIM with the current editor caret in window-relative device coordinates before composition starts when geometry is available.

#### Scenario: Popup-only preedit after caret movement
- **WHEN** focus precedes layout or the user moves the caret before starting Chinese input in Visual Edit or Source
- **THEN** the client supplies the updated position before forwarding the initiating key without waiting for an inline preedit callback
- **AND** composition, cancellation and undo still use the active input handler

### Requirement: Frame-independent preview link clicks
Read mode SHALL process a primary-button link press and release in the same rendered frame exactly once, using the active document's link resolution.

#### Scenario: Quick first click on a missing relative target
- **WHEN** a user presses and releases a relative Markdown link before another paint and the target does not exist
- **THEN** the first click reports an open failure and leaves the source active

#### Scenario: Quick first click on an existing relative target
- **WHEN** the same gesture hits an existing sibling file
- **THEN** Markion opens or focuses the target in the application and preserves unsaved edits

#### Scenario: Selection across a link
- **WHEN** dragging makes a nonempty selection or the pointer is released outside the link
- **THEN** no link opens and the selection gesture terminates
