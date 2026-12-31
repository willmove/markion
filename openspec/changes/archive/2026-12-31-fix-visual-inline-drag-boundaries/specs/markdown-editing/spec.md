## ADDED Requirements

### Requirement: Visual drags respect hidden inline boundaries

In Visual Edit a drag within hidden inline formatting SHALL select only the corresponding content bytes in either direction. Copy, cut and replacement SHALL use that range. Drags spanning complete formatted text and adjacent prose SHALL include paired syntax. Single-click caret placement, atomic token snapping and explicit source selection SHALL remain unchanged.

#### Scenario: Drag over strong text before punctuation
- **WHEN** a user drags over just `bold 中文` in `格式 **bold 中文**、后文` in either direction
- **THEN** copying yields `bold 中文` and replacing the selection with `8` produces `格式 **8**、后文`
- **AND** one undo restores the original bytes

#### Scenario: Selection ends inside a styled passage
- **WHEN** a user drags over a suffix of emphasis, strikethrough, inline code or a link label up to its last displayed character
- **THEN** the selected range excludes the invisible closing syntax and any link destination

#### Scenario: Drag extends across a complete formatted span
- **WHEN** a user selects the visible text from the start of `a **bold** tail` through the last character of `bold`
- **THEN** the selection covers `a **bold**` and leaves the following space and text untouched

#### Scenario: Table cell editing keeps its boundaries
- **WHEN** a user drags over formatted text within one rendered table cell
- **THEN** replacement preserves the surrounding inline syntax, neighboring cells and table delimiters
