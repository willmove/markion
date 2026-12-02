## ADDED Requirements

### Requirement: Interface zoom
Preferences → General SHALL offer localized interface zoom choices of 80%, 90%, 100%, 110%, 125%, and 150%. Changing the choice SHALL scale and reflow the in-window menus, buttons, icons, panels, and document surfaces immediately. The app SHALL retain independent document font settings, export sizes, and native window bounds. It SHALL persist the percentage as `interface_zoom` in `config.toml` and use 100% for absent or unsupported values and after resetting preferences.

#### Scenario: The interface updates live
- **WHEN** a user chooses 125% from General preferences
- **THEN** the entire in-window interface enlarges and the preferences stay accessible in the available window area
- **AND** the setting survives restart

#### Scenario: Input follows the zoomed view
- **WHEN** a user clicks, scrolls, drags, or invokes IME in a zoomed window
- **THEN** interaction and composition geometry follow the on-screen controls and caret
- **AND** the native window retains its saved dimensions

#### Scenario: Defaults remain safe
- **WHEN** the user loads a configuration with a missing or unsupported percentage or resets preferences
- **THEN** the interface uses 100% and other valid loaded preferences remain readable
