## ADDED Requirements

### Requirement: Windows application linking omits unused export sidecars

Windows MSVC builds SHALL produce the application executable without unused import-library and export-object sidecars. Executable exports, application resources and linker diagnostics SHALL remain available.

#### Scenario: The Windows executable links against statically bundled dependencies

- **WHEN** Cargo links the Markion executable with an MSVC-compatible linker
- **THEN** it builds the executable and retains its exported symbols
- **AND** generating the executable does not produce the unused import and export sidecars
