## ADDED Requirements

### Requirement: Unterminated HTML tags never stall preview decomposition

HTML preview decomposition SHALL terminate for any input, including raw-HTML fragments that end inside a tag. When the scan sits on a `<` that has no unquoted `>` anywhere in the remaining fragment, that character SHALL be consumed as literal text and scanning SHALL continue after it, so the remaining bytes stay source-faithful. Derivation SHALL NOT loop, stall, or leave the editing surface unresponsive on such input. Complete tags SHALL keep their existing parsed behavior.

#### Scenario: Fragment ending inside a tag still derives

- **WHEN** a raw-HTML block ends in the middle of a tag, such as a fragment whose final line is `  <path `
- **THEN** preview derivation completes and returns parts for the fragment
- **AND** the unterminated `<` and the bytes after it are presented as literal text

#### Scenario: Unterminated tag inside a table fragment

- **WHEN** an HTML table fragment ends with an unterminated tag that has no closing `>`
- **THEN** derivation completes without stalling
- **AND** the fragment falls back to the existing malformed-table rendering

#### Scenario: Complete tags keep their parsed behavior

- **WHEN** a fragment contains only complete tags
- **THEN** decomposition produces the same parts as before, with tags still parsed as tags