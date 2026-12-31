## ADDED Requirements

### Requirement: Windows native backdrop verification closes its window before exit

The Windows alpha test SHALL retain the expected pixel assertions and verify that its native window is destroyed before stopping the event loop. It SHALL report failed cleanup within a bounded time.

#### Scenario: Normal and fallback rendering
- **WHEN** the native alpha test completes its Compact and Standard samples with DirectComposition enabled or explicitly disabled
- **THEN** the test releases its window while the foreground loop can still deliver focus and destruction messages
- **AND** a passing test requires both correct alpha values and clean exit

#### Scenario: Failure during sampling
- **WHEN** rendering a sample fails after opening the window
- **THEN** the test attempts the same window cleanup and reports the failure
