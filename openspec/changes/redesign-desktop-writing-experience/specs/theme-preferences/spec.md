## MODIFIED Requirements

### Requirement: Preferences tab strip SHALL stay on one row
The Preferences panel tab strip SHALL lay out every preferences tab on a single non-wrapping row, in the existing tab order. Tabs SHALL size to their labels instead of using a minimum width that forces a second row. When the panel is narrower than the labels, the strip SHALL scroll horizontally and every tab SHALL remain reachable. The strip SHALL NOT wrap a tab onto a second row. Opening File → Preferences SHALL still land on General.

#### Scenario: Six tabs stay on one row
- **WHEN** a user accustomed to the original General, Appearance, Images, Shortcuts, Export and AI Agent tabs opens Preferences
- **THEN** those six tabs retain their relative order on one row alongside the Editor tab

#### Scenario: Seven tabs stay on one row
- **WHEN** the Preferences panel is open at its normal width in Simplified Chinese
- **THEN** General, Appearance, Images, Shortcuts, Export, Editor, and AI Agent appear on one row
- **AND** no tab is placed on a second row

#### Scenario: Narrow panel scrolls the strip
- **WHEN** the preferences panel is narrower than the combined tab labels
- **THEN** the tab strip scrolls horizontally
- **AND** the user can still activate every tab, including AI Agent

#### Scenario: Opening Preferences lands on General
- **WHEN** the user opens the Preferences panel from File → Preferences
- **THEN** the General tab is active

#### Scenario: Cross-tab setting search
- **WHEN** a user searches for an appearance or editor setting and activates a result by keyboard
- **THEN** the correct tab becomes visible with the identified setting or section in view
- **AND** dismissing the search does not edit the document or change an unrelated preference

## ADDED Requirements

### Requirement: Reversible layout controls close to the document
Read and Visual Edit SHALL expose a localized layout preview from the mode controls as well as the existing detailed typography preferences. The preview SHALL offer the default 800 logical pixel maximum, a 44 em reading measure, full width and access to a valid custom measure of 32 through 60 em. It SHALL show the current effective choice including custom values, disclose the scope of shared settings and change persisted values only upon explicit application. Width changes SHALL NOT change text size, interface zoom, Source width or Split Preview width.

#### Scenario: Existing custom measure
- **WHEN** a user with a saved 47 em measure opens the layout controls with adaptive width off
- **THEN** 47 em is identified as current and simply opening or closing the controls preserves that value

#### Scenario: Preview and cancel
- **WHEN** a writer previews another width or typography sample and cancels, dismisses or changes documents without applying
- **THEN** the previous appearance, saved preferences, anchor and selection remain effective and the draft is discarded
- **AND** source, history and derived Markdown data remain unchanged

#### Scenario: Apply full width and restore a custom choice
- **WHEN** a writer applies full width with a previous custom measure
- **THEN** adaptive width persists through restart and leaves the saved custom measure available for later reselection
- **AND** explicitly applying the default width clears the measure and disables adaptive width

#### Scenario: Explicit long-form width
- **WHEN** a writer applies the 44 em width at a rendered body size of 16 logical pixels
- **THEN** the unconstrained maximum is 704 logical pixels, the column narrows to fit smaller panes and the grip remains reachable without covering body text
- **AND** changing only width leaves line spacing, font families, body size and paragraph gap untouched

### Requirement: Shared appearance across desktop controls
Equivalent control roles SHALL follow the same effective appearance, text sizing and interaction-state conventions across window chrome, menus, settings and auxiliary panels. Keyboard focus, current selection, destructive intent and availability SHALL remain distinguishable when combined. A change of theme or interface scale SHALL update visible controls without resetting the document, overriding saved custom values or applying a pending preference edit.

#### Scenario: Change theme with a focused selection
- **WHEN** the system theme changes while a selected option has keyboard focus
- **THEN** the option retains its selection indicator and focus cue under the new colors
- **AND** a disabled destructive action cannot become active when hovered or confirmed

#### Scenario: Reuse a sparse custom theme
- **WHEN** an older theme omits a value used by a new control role
- **THEN** corresponding controls resolve the same fallback in a writing menu and a supporting panel
- **AND** existing explicit overrides survive and opening either surface does not rewrite the theme file
