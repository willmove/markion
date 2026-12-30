## MODIFIED Requirements

### Requirement: Compact table-specific context menus
A table-cell editing context menu SHALL omit block type conversions and block/image insertion controls. It SHALL offer each inline Link action only once. It SHALL present applicable selection clipboard and formatting actions first, then separate Row and Column entries whose bounded side flyouts contain their respective existing checked operations, followed by a separately labeled whole-unit group. Whole-table operations SHALL remain at the root, with labels naming Table explicitly. Hover SHALL open either flyout without a click. Right/Enter and click SHALL remain supported. Pointer, keyboard, back navigation, scrolling and click-away SHALL preserve source, selection and caches, including short windows and left-flipped flyouts. Stale submenu targets SHALL be rejected just like root targets.

#### Scenario: Safe cell catalog and separate axis flyouts
- **WHEN** the user opens a context menu inside a table cell
- **THEN** heading, list, quote, code-block, divider, table and image insertion/conversion controls are absent and Link occurs at most once
- **AND** separate Row and Column entries open only their respective axis operations beside the root without a left click, while whole-table operations remain directly available at the root
- **AND** Left or Back returns to the root, while outside clicks and tab changes dismiss the complete menu

#### Scenario: Structural commands and selection refer to different cells
- **WHEN** the user selects a rectangle and right-clicks a different editable cell
- **THEN** the first group describes selection operations and the next two groups visibly target the clicked row and column
- **AND** Copy retains the selected matrix and destructive actions identify cells, a row, a column or the complete owning unit
- **AND** existing header and column restrictions and stale-target checks still apply

## ADDED Requirements

### Requirement: Explicit table ownership
The table grip SHALL present only supported whole-unit operations, including the existing eligible column equalization, quote wrapping and Insert Below actions, and name any enclosing quote affected by a complete-unit edit.

#### Scenario: Table nested in a quote
- **WHEN** a quoted table is owned by its enclosing quote and its grip is opened
- **THEN** complete-unit actions identify that quote, cell-specific controls are absent and unsupported equalization or additional quote wrapping is unavailable

### Requirement: Outline explains missing headings
An open Outline with no applicable headings SHALL explain whether there are no headings or the content lacks outline support, and offer a localized way to close it. Changes to heading count SHALL NOT override the user's requested layout.

#### Scenario: Heading added to an empty outline
- **WHEN** the open Outline has no headings and the first heading is authored
- **THEN** the localized empty state gives way to a navigable heading in the same panel without toggling or resizing it
- **AND** removing the final heading restores the empty state and a reachable collapse action

#### Scenario: Non-Markdown tab
- **WHEN** an image or source-only document with no outline support is activated while Outline is open
- **THEN** Outline explains the unavailable structure without deriving Markdown or changing another tab's folding state
