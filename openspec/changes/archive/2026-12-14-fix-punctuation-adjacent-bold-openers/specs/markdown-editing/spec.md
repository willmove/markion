## ADDED Requirements

### Requirement: Strong emphasis can begin with punctuation next to text
With punctuation-adjacent bold enabled, an exact unescaped `**` between non-whitespace, non-punctuation text and punctuation SHALL be eligible to open strong emphasis if it did not close earlier formatting. It SHALL require a matching pair of asterisks in the same inline context. The closing pair MAY use the existing punctuation-adjacent closing rule. Read, Split Preview, Visual Edit, and document HTML SHALL agree on the bold content. The extension SHALL preserve original source ranges, escapes, code, and the usual behavior of other delimiters.

#### Scenario: Both ends touch punctuation
- **WHEN** the setting is enabled and the source contains `通过**“三层软硬绑定”**将` or `采用**“实拍”**`
- **THEN** the quoted phrase including both quotes is bold and the surrounding words are plain
- **AND** Visual Edit maps the two marker pairs to their original byte ranges

#### Scenario: A quoted phrase follows ordinary bold
- **WHEN** the setting is enabled and the source contains `的**精品独家漫剧**及**“真人+AI特效”混合剧**给予`
- **THEN** the two phrases are independently bold and `及` and `给予` stay plain

#### Scenario: Literal and incomplete delimiters
- **WHEN** the setting is enabled and a phrase is written as `通过\*\*“示例”\*\*将`, appears inside inline code, or ends with only one asterisk as in `采用**“示例”*`
- **THEN** those markers remain literal and introduce no emphasis

#### Scenario: Standard parsing remains available
- **WHEN** the user switches the setting off
- **THEN** text such as `采用**“实拍”**` follows standard CommonMark emphasis rules without changing document content or edit history
