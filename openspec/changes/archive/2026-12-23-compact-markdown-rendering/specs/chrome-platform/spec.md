## ADDED Requirements

### Requirement: Separate reading and source counts

Status details SHALL distinguish raw Markdown character counts from a prose reading count.

#### Scenario: Mixed Chinese and Latin prose

- **WHEN** the user inspects detailed counts for prose mixed with fences
- **THEN** the reading count treats Chinese characters and Latin words as reading units and excludes fence payloads and Markdown markers
- **AND** the source character count remains available
