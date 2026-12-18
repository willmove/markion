## MODIFIED Requirements

### Requirement: Context-sensitive inline input conversion
Auto-pairing SHALL repair the exact auto-paired `**` + Space sequence at a legal unordered-list start into `* ` in the same canonical edit as the typed Space. Immediately after an HTTP(S) or `www.` token, typed whitespace SHALL serialize one Markdown link with a normalized destination. Conversion SHALL NOT run during IME composition or inside code, math, diagram, front-matter, HTML, or other restricted source fields. The shared input rules SHALL keep inspections and edits within valid UTF-8 boundaries.

#### Scenario: Bullet marker after auto-pair
- **WHEN** auto-pairing produced `**` at a legal block start and the user types Space between the markers
- **THEN** the source becomes `* ` with the caret after the Space
- **AND** the complete change is one undoable canonical edit

#### Scenario: Space before inline asterisks after a multibyte character
- **WHEN** the user types Space at an inline boundary such as `传统|**微凸点**`, where `|` is the caret immediately after a multibyte prose character, in Visual Edit or the Markdown source editor with auto-pair enabled
- **THEN** the editor inserts one literal Space at the caret and places the caret after it
- **AND** the existing text and delimiters remain intact
- **AND** one Undo restores the previous source and caret

#### Scenario: URL becomes a link
- **WHEN** the user types whitespace after a recognized URL token in unrestricted prose
- **THEN** the token becomes `[token](destination)`, with `https://` prepended to a `www.` destination
- **AND** the caret moves after the link and the change uses one undoable source mutation

#### Scenario: Restricted context stays literal
- **WHEN** the same input occurs during IME composition or in a restricted source field
- **THEN** no pairing repair or URL conversion occurs

#### Scenario: Literal whitespace inside source payloads
- **WHEN** an author types a URL and then a separate space inside fenced code, math, or a diagram in Source or Split Preview
- **THEN** the source retains the literal URL and trailing space
- **AND** the same input in ordinary prose still creates one Markdown link
