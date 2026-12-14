## ADDED Requirements

### Requirement: WeChat preview inherits punctuation-adjacent bold at launch
Each MarkNice session SHALL capture the active document's punctuation-adjacent bold preference. When enabled, paired unescaped double asterisks SHALL support punctuation immediately inside the opening or closing markers next to ordinary text without spaces. The rule SHALL apply to desktop and phone previews, browser edits and rich output. Copy Markdown SHALL preserve the current source.

#### Scenario: Adjacent strong phrases
- **WHEN** the setting is on and the session renders `采用**“实拍”**及**“真人+AI”混合剧**给予` or `**接口（PHY）**以及部分**缓存**`
- **THEN** each phrase including its punctuation is independently bold in the preview and rich copy
- **AND** the intervening and surrounding prose stays plain

#### Scenario: Literal asterisks remain visible
- **WHEN** the user enters `通过\*\*“示例”\*\*将` or types a quoted bold example inside a code span or fenced code block
- **THEN** the preview preserves the literal stars without adding emphasis

#### Scenario: Separate settings per session
- **WHEN** a user launches a session with the preference enabled, switches it off in Markion and launches another session
- **THEN** the second session follows the standard bundled parser's emphasis rules
- **AND** the first session retains the enabled rule across edits and theme changes without modifying the desktop document
