## ADDED Requirements

### Requirement: Quick Open honors effective shortcuts
Quick Open SHALL default to Ctrl+P on Windows/Linux and Cmd+P on macOS and SHALL support capture and live rebinding. An existing valid override occupying that key SHALL retain it. The menu SHALL remain usable with no shortcut. Fixed navigation and redo alias collisions SHALL be rejected with localized feedback.

#### Scenario: Existing profile owns the new key
- **WHEN** a user has assigned the default Quick Open chord to another action
- **THEN** the original action keeps its chord and Quick Open is available from View without claiming it

#### Scenario: Fixed movement and action collisions
- **WHEN** a user attempts to bind Quick Open to the platform word-right, Shift+F10, alternate redo or effective PDF shortcut
- **THEN** the conflict is identified and both bindings stay unchanged
