## ADDED Requirements

### Requirement: Bounded repeated Markdown context checks
For the same source-mapped version the editor SHALL reuse global Markdown context classification between derivation and visual assembly. Edits affecting global context SHALL retain full-parse fallback. The result MUST preserve canonical byte ranges and identity reconciliation.

#### Scenario: Local edit between cached versions
- **WHEN** a local insertion or deletion reuses an existing source-mapped version
- **THEN** the previous version's global-context scan is not repeated and the resulting visual projection agrees with a fresh full parse

#### Scenario: A local edit introduces global syntax
- **WHEN** the new source contains a reference definition or an unclosed fence
- **THEN** the full derivation fallback applies even when the prior version was locally parseable
