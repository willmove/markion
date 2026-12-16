## ADDED Requirements

### Requirement: Find feedback follows tab activation
Visible Find counts and status feedback SHALL describe the active document after a tab change, including an empty result.

#### Scenario: No hits after switching
- **WHEN** the user switches from three matches to a tab with no occurrences while Find is open
- **THEN** the Find overlay and status show no matches without requiring another query
