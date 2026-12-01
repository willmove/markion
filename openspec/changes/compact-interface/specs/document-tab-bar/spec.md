## ADDED Requirements

### Requirement: Compact mode embeds the tab strip in the shared row
The Compact interface SHALL place the tab strip in the same row as the menu icon, including when only one document is open. Overflow scrolling, active-tab reveal, pinned actions, and tab interactions SHALL remain available.

#### Scenario: A single document is visible in the Compact row
- **WHEN** the Compact interface is active with one open tab
- **THEN** the tab and the pinned new-tab button appear in the same row as the menu icon
