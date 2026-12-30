## ADDED Requirements

### Requirement: Observable long-form interaction
Matched large-document measurements SHALL include the submitted input count, observed paint samples, first/middle/last positions, latency distribution, scroll intervals, byte equality and the window activity and input delivery limitations. Interactive improvements SHALL retain idle quiescence, coalescing, normal power safeguards and per-version caching.

#### Scenario: Judge the continuous typing target
- **WHEN** comparing a 1 MiB mixed-language draft against c75e68c5 on the same host
- **THEN** report the pooled nearest-rank P95 for continuous input and each position, compare with the 20 percent target, and disclose any coalesced or missing paints

#### Scenario: Compare scrolling
- **WHEN** replaying small and large steps for thirty seconds each
- **THEN** disclose the measured callback boundaries and report the P95 and count of gaps over fifty milliseconds for each step
