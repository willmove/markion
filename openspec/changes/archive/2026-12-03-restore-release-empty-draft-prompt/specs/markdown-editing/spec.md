## ADDED Requirements

### Requirement: Empty Visual Edit documents display the writing prompt in distributed builds

Visual Edit SHALL display the localized writing prompt and provide an editable first line when the Markdown source is empty in a distributed build. The prompt SHALL be presentation-only.

#### Scenario: Open or create an empty document
- **WHEN** the user enters Visual Edit with a newly created draft or an empty Markdown file
- **THEN** the prompt is visible in the writing column and the user can begin typing on that line

#### Scenario: Deleting all text restores the prompt
- **WHEN** the user clears a document in Visual Edit
- **THEN** the prompt returns and the source is empty
