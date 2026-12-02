## ADDED Requirements

### Requirement: Current-document text editing commands
In Source, Split Preview, and Visual Edit, editor text commands SHALL use the current source selection or an exact source range calculated for the active document. An earlier operating-system text query SHALL NOT prevent these commands from editing the current document. Platform callbacks with explicit ranges SHALL still be rejected when the reported document instance or version has changed.

#### Scenario: Backspace removes a blank line after another edit
- **WHEN** the operating system queries the document, an intervening edit changes the document, and the user presses Backspace at the start of an authored blank line
- **THEN** the command removes the preceding LF or complete CRLF, without changing any other source bytes
- **AND** one Undo restores the exact source and prior caret

#### Scenario: Delete at the end of the preceding line after another edit
- **WHEN** the operating system queries the document, an intervening edit changes the document, and the user presses Delete at the end of the line before an authored blank line
- **THEN** the command removes the following LF or complete CRLF and leaves the caret at the same source position
- **AND** one Undo restores the exact source and prior caret

#### Scenario: A stale IME callback follows a local command
- **WHEN** a platform callback supplies a range based on an earlier document version after an editor text command succeeds
- **THEN** the callback is rejected and leaves the current source, version, and undo history intact

#### Scenario: A local command follows an invalidated composition
- **WHEN** a document edit invalidates the range owned by an active IME composition and the user invokes an editor text command
- **THEN** the command uses the current source range or selection and clears the invalidated composition state
