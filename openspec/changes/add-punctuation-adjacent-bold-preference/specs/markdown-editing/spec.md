## MODIFIED Requirements

### Requirement: Markdown parsing via CommonMark + GFM

The parser SHALL parse Markdown using `pulldown-cmark` configured for CommonMark conformance plus the GitHub Flavored Markdown extensions in use (tables, task lists, strikethrough, footnotes, superscript/subscript, highlight, autolinks). When the punctuation-adjacent bold preference is enabled, an exact run of two unescaped asterisks immediately preceded by punctuation and followed by non-whitespace, non-punctuation text SHALL additionally be eligible to close strong emphasis. This added match SHALL require a valid opening delimiter with two available asterisks and preserve normal inline parsing boundaries and precedence. Parsing SHALL produce structured data consumed by the preview, Visual Edit, outline, stats, and search subsystems. Source-mapped Visual Edit derivation SHALL incrementally reuse independently parseable top-level regions after a localized source edit and SHALL fall back to a full-document parse whenever global Markdown context, region boundaries, or exact source ranges are uncertain. Incremental and fallback output SHALL be semantically and byte-range equivalent to a full parse of the current canonical source with the same preference value.

#### Scenario: Local edit reparses affected safe regions
- **WHEN** a source edit is confined to an independently parseable top-level region
- **THEN** source-mapped derivation reparses that region and bounded boundary context
- **AND** text-identical unaffected regions are reused without reparsing

#### Scenario: Globally scoped syntax uses full fallback
- **WHEN** an edit can affect reference definitions, footnotes, front matter, an unclosed fence, HTML block boundaries, or another cross-region parse dependency
- **THEN** the editor derives the source-mapped model through the full-document parser
- **AND** it does not publish a speculative incremental mapping

#### Scenario: Incremental output equals full parse
- **WHEN** incremental derivation accepts an edit sequence containing insertions, deletions, replacements, UTF-8 text, block splits, or block merges
- **THEN** its block variants, content, ordering, outline, and every source range equal a full parse of the same canonical source after each edit

#### Scenario: Extended inline syntax is recognized
- **WHEN** the document contains `==highlight==`, `^superscript^`, `~subscript~`, task list items, or footnote references
- **THEN** the parser recognizes these constructs and the preview renders them with their respective styles

#### Scenario: Nested Markdown constructs are preserved
- **WHEN** a block construct contains inline or nested constructs (e.g. a list with nested code, a blockquote with a table)
- **THEN** the parser handles the nesting per CommonMark precedence rules

#### Scenario: Closing markers are followed immediately by text
- **WHEN** the document contains `**高速接口（PHY）**以及缓存` or `**Hello!**World`
- **THEN** with the preference off, the construction follows standard CommonMark emphasis rules
- **AND** with the preference on, Visual Edit, Split Preview, and Read render the entire phrase through the punctuation as bold, with the trailing text in its ordinary style
- **AND** Visual Edit uses the authored double asterisk ranges for caret reveal and selection mapping

#### Scenario: The extension is confined to strong emphasis in Markdown prose
- **WHEN** the preference is enabled
- **THEN** the additional closing rule applies only to strong emphasis, preserving the standard interpretation of single-asterisk, underscore, escaped, and code-span examples
