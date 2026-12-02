## ADDED Requirements

### Requirement: Unsaved-changes confirmation follows the active theme
When closing an unsaved tab, closing the window with unsaved tabs, or quitting with unsaved tabs, Markion SHALL present an in-window confirmation using the active theme's surface, text, border, and control colors. The confirmation SHALL offer localized Save, Don't Save, and Cancel with existing save, recovery, and close behavior. It SHALL accept pointer and keyboard input and treat Escape as Cancel.

#### Scenario: Dark theme on close or quit
- **WHEN** the user closes an unsaved tab or exits Markion with unsaved changes while a dark theme is active
- **THEN** the dialog and its controls follow the dark theme
- **AND** the chosen action follows the same save, discard, or cancel path as before

#### Scenario: Escape leaves the document open
- **WHEN** the user presses Escape in the confirmation
- **THEN** the dialog closes and the original document and its unsaved text remain available
