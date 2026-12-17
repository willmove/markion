## ADDED Requirements

### Requirement: Legacy Source shortcut ownership
A saved Source/Split override matching the platform default Paste Plain Text chord SHALL survive startup and preference writes. Only Source/Split SHALL dispatch that chord. Plain paste SHALL remain available in menus without a conflicting key label until assigned another key or the original key is released.

#### Scenario: Restore and reset a migrated profile
- **WHEN** a Linux user restarts with Ctrl+Alt+V saved for Source and no explicit plain paste binding
- **THEN** that chord switches Source/Split and clearing the override restores plain paste on Ctrl+Alt+V

#### Scenario: Capture a conflicting assignment
- **WHEN** the user attempts to newly capture an occupied key in preferences
- **THEN** the conflict remains visible and neither existing binding changes
