## ADDED Requirements

### Requirement: Bounded malformed HTML tag lookahead
In shared preview and table scanning, work spent looking ahead for tag endings SHALL be bounded linearly in the fragment length for repeated truncated candidates.

#### Scenario: Repeated incomplete candidates
- **WHEN** an HTML fragment or cell contains a long run of incomplete tags or an unterminated quoted attribute
- **THEN** the scanner preserves literal fallback, recovers subsequent complete tags and avoids repeated scans of the same suffix

#### Scenario: Repeated raw-text openers
- **WHEN** script or style opening tags repeat without a closing tag
- **THEN** the scanner consumes the hidden suffix once per pass
