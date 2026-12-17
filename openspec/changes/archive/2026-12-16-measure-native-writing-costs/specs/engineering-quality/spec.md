## ADDED Requirements

### Requirement: Comparable native workload evidence
Native performance reports SHALL distinguish fresh processes, warm launches, running-instance reuse and actual cache state. They SHALL record first input reliability, document sizes and edit positions, source preservation, observed process counters and measurement endpoints with sample counts, median, P95 and maximum. Missing counters or platform runs SHALL be identified explicitly.

#### Scenario: Compare native editing runs
- **WHEN** a contributor measures mixed documents on one host
- **THEN** raw samples identify the build and workload and separate callback, model and external input timing

#### Scenario: Check retention after warmup
- **WHEN** a contributor measures foreground and background windows with multiple tab counts
- **THEN** the report records elapsed observation windows, repeated image and diagram cycles and distinguishes unavailable counters from zero
