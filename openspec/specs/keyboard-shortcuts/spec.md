# keyboard-shortcuts Specification

## Purpose
Provide consistent platform shortcuts, persistent user overrides, live rebinding, and discoverable action labels throughout the editor.

## Requirements

### Requirement: Effective bindings resolve from defaults plus overrides
The editor SHALL maintain a registry of customizable menu-action shortcuts, each with a stable kebab-case action id, a default GPUI keystroke binding, and curated default display labels for Windows/Linux and macOS. The effective binding of an action SHALL be its stored override when present and valid, otherwise the default. The keymap, in-window menu shortcut labels, and the shortcut reference list SHALL all render and dispatch from the same effective binding.

#### Scenario: Defaults apply with no overrides
- **WHEN** no override exists for an action
- **THEN** the action is bound to its default keystroke and menus and the reference list show the curated default label

#### Scenario: Override applies everywhere
- **WHEN** an action has a valid override
- **THEN** pressing the override keystroke dispatches the action, the default keystroke no longer dispatches it, and both the menu label and the reference list show the override binding

### Requirement: Shortcut editing UI in the Preferences panel
The Preferences panel SHALL provide a Shortcuts tab listing every customizable action in the categorized reference layout (platform tabs and category sidebar). Each row SHALL allow capture-based reassignment: activating the row's binding prompts for a key press, and the next key combination becomes the candidate binding. Escape SHALL cancel capture. A row with an active override SHALL offer a per-action reset that restores the default binding.

#### Scenario: Capture assigns a new binding
- **WHEN** the user activates a binding and presses a valid new key combination
- **THEN** the override is applied, persisted, and visible in the row and menus

#### Scenario: Bare printable key is rejected
- **WHEN** the captured keystroke is a printable key without modifiers and not a function key (F1-F12)
- **THEN** the assignment is rejected with localized inline feedback and the previous binding remains

#### Scenario: Conflicting binding is rejected
- **WHEN** the captured keystroke equals another action's effective binding or a reserved fixed binding
- **THEN** the assignment is rejected with localized inline feedback naming the conflicting target, and both actions keep their prior bindings

#### Scenario: Escape cancels capture
- **WHEN** the user presses Escape while a row is capturing
- **THEN** capture mode ends with no change to any binding

#### Scenario: Per-action reset restores the default
- **WHEN** the user resets an action that has an override
- **THEN** the override is removed, the default binding applies again, and the change persists

### Requirement: Shortcut override persistence
The editor SHALL persist shortcut overrides in `config.toml` as a `[shortcuts]` table mapping action id to GPUI keystroke string, omitting the table when no overrides exist. On load, entries with unknown action ids or keystroke strings that fail parsing SHALL be dropped with a diagnostic log line, and the affected actions SHALL use their defaults. The global preferences reset SHALL clear all shortcut overrides.

#### Scenario: Overrides round-trip
- **WHEN** the user sets an override and restarts the editor
- **THEN** the override is loaded from `config.toml` and the action uses the overridden binding

#### Scenario: Invalid entries fall back to defaults
- **WHEN** `config.toml` contains an unknown action id or an unparseable keystroke in `[shortcuts]`
- **THEN** that entry is ignored with a log line, the action uses its default binding, and the editor starts normally

#### Scenario: Missing table means defaults
- **WHEN** `config.toml` has no `[shortcuts]` table
- **THEN** every action uses its default binding

#### Scenario: Preferences reset clears overrides
- **WHEN** the user resets preferences
- **THEN** all shortcut overrides are removed and every action returns to its default binding

### Requirement: Rebinding applies live without restart
Changing, resetting, or clearing shortcut overrides SHALL update the application's active keymap immediately via a full rebind, without requiring a restart. The rebind SHALL restore the complete binding set, so fixed core-editing keys and file-tree keys keep working after any shortcut change.

#### Scenario: New binding works immediately
- **WHEN** the user assigns a new binding to an action
- **THEN** the new keystroke dispatches the action in the same session without restarting

#### Scenario: Fixed keys survive rebinding
- **WHEN** any shortcut override is applied or cleared
- **THEN** core editing keys (arrows, backspace, enter, tab) and file-tree keys continue to work as before

### Requirement: Fixed baseline navigation bindings
The editor SHALL install fixed baseline bindings for word movement/deletion, line-boundary selection, and page navigation. On macOS, word movement/deletion SHALL use Option+Arrow/Backspace; on Windows and Linux it SHALL use Ctrl+Arrow/Backspace. Shift+Home/End and PageUp/PageDown SHALL use their conventional forms. These fixed baseline actions SHALL coexist with, but not require entries in, the customizable menu-action override registry.

#### Scenario: Platform word bindings
- **WHEN** the user invokes the platform word-navigation or word-deletion binding
- **THEN** the corresponding Unicode-aware baseline action runs
- **AND** applying or clearing a menu-action shortcut override leaves the fixed baseline bindings installed

### Requirement: Redo supports both platform-conventional aliases
The Redo action SHALL be installed through both `secondary-y` and `secondary-shift-z`: Ctrl+Y and Ctrl+Shift+Z on Windows/Linux, and Cmd+Y and Cmd+Shift+Z on macOS. Both SHALL dispatch the same history operation, and shortcut documentation SHALL list both. This supersedes the earlier requirement that prohibited the Shift+Z alias.

#### Scenario: Either Redo alias works
- **WHEN** the user presses either supported Redo combination
- **THEN** exactly one redo operation occurs for that key press
- **AND** menu-action shortcut rebinding does not remove the other fixed editing bindings

### Requirement: AI panel entry SHALL use the customizable shortcut registry
The editor SHALL register a stable `toggle-ai-panel` action using Ctrl+Shift+A on Windows/Linux and Cmd+Shift+A on macOS. Its effective binding SHALL appear in the localized menu/reference and participate in conflict validation and live rebinding. When AI is disabled or not configured, invoking the explicit action SHALL open AI setup without enabling AI or sending a request. With a configured profile it SHALL toggle the panel and transfer focus deliberately between composer and editor. Composer-local editing bindings SHALL not invoke document editing commands.

#### Scenario: Shortcut opens AI setup
- **WHEN** the user invokes the AI panel action with AI disabled
- **THEN** Preferences opens on AI and AI remains disabled until the user explicitly enables it

#### Scenario: Override applies consistently
- **WHEN** the user assigns a valid override for `toggle-ai-panel`
- **THEN** dispatch, menu labels, and the shortcut reference immediately use that override

#### Scenario: Composer has focus
- **WHEN** the user invokes editing keys while the AI composer has focus
- **THEN** only the composer is edited and the active document's text/selection are unchanged

### Requirement: Quick Open honors effective shortcuts
Quick Open SHALL default to Ctrl+P on Windows/Linux and Cmd+P on macOS and SHALL support capture and live rebinding. An existing valid override occupying that key SHALL retain it. The menu SHALL remain usable with no shortcut. Fixed navigation and redo alias collisions SHALL be rejected with localized feedback.

#### Scenario: Existing profile owns the new key
- **WHEN** a user has assigned the default Quick Open chord to another action
- **THEN** the original action keeps its chord and Quick Open is available from View without claiming it

#### Scenario: Fixed movement and action collisions
- **WHEN** a user attempts to bind Quick Open to the platform word-right, Shift+F10, alternate redo or effective PDF shortcut
- **THEN** the conflict is identified and both bindings stay unchanged

### Requirement: Legacy Source shortcut ownership
A saved Source/Split override matching the platform default Paste Plain Text chord SHALL survive startup and preference writes. Only Source/Split SHALL dispatch that chord. Plain paste SHALL remain available in menus without a conflicting key label until assigned another key or the original key is released.

#### Scenario: Restore and reset a migrated profile
- **WHEN** a Linux user restarts with Ctrl+Alt+V saved for Source and no explicit plain paste binding
- **THEN** that chord switches Source/Split and clearing the override restores plain paste on Ctrl+Alt+V

#### Scenario: Capture a conflicting assignment
- **WHEN** the user attempts to newly capture an occupied key in preferences
- **THEN** the conflict remains visible and neither existing binding changes

### Requirement: Active shortcut capture consumes keyboard events
An active shortcut recorder SHALL consume the combination it evaluates, including conflicts, so the underlying action and native menu cannot also run.

#### Scenario: Capturing a menu shortcut already in use
- **WHEN** a user assigns the current Open shortcut to New
- **THEN** the recorder displays the conflict and no file picker opens
