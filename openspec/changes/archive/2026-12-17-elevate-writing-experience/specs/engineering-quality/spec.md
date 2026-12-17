## ADDED Requirements

### Requirement: Observable writing responsiveness
Changes targeting visible typing performance SHALL avoid unnecessary document-wide work on the critical path and include matched desktop evidence separating in-process timings from observed window updates. An opt-in local comparison build SHALL use independent settings, session and cache storage without replacing an installed application.

#### Scenario: Compare long drafts on macOS
- **WHEN** recording a local before and after comparison
- **THEN** the report identifies builds, environment, fixture, editing positions, sample counts, latency distributions, correctness checks, regressions and limits on interpreting window timestamps

#### Scenario: Launch the local comparison build
- **WHEN** the comparison build is opened with no prior preview state
- **THEN** it starts with independent preferences and does not reuse the installed application's session
