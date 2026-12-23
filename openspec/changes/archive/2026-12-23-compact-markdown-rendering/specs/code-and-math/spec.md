## ADDED Requirements

### Requirement: Compact fenced commands

Rendered fences SHALL use compact insets and reveal the language and applicable actions on pointer hover or Visual Edit interaction without reserving a header row.

#### Scenario: A command in a list

- **WHEN** the user views a list fence in any rendered mode
- **THEN** the first command starts at the normal code inset without a second copy of the container indent
- **AND** indentation within code, the underlying source and caret offsets remain intact

#### Scenario: Actions appear on demand

- **WHEN** a user hovers a fence or edits its payload
- **THEN** applicable copy, format and language controls remain available without changing its height

#### Scenario: Shell highlighting

- **WHEN** a supported shell fence contains commands and options
- **THEN** syntax colors distinguish commands and options from ordinary arguments and preserve string and comment styling
