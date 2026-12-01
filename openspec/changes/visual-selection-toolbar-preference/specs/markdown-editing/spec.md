## MODIFIED Requirements

### Requirement: Visual Edit SHALL provide selection-contextual formatting controls
When Visual Edit owns a non-empty, exactly source-mapped text selection, invoking the existing Visual Edit context menu for the block that completely owns that selection SHALL expose a distinct formatting group containing Bold, Italic, Inline Code, and Link. The formatting group SHALL be available through both pointer and keyboard context-menu invocation, and eligible block operations SHALL remain reachable in the same menu. Invoking a formatting action SHALL revalidate the captured document version, exact selection, and safe source ownership before using the existing canonical Markdown mutation, semantic undo, selection, autosave, and exact UTF-8 source paths. The menu SHALL expose the same actions regardless of the automatic toolbar preference. Merely opening, positioning, navigating, or dismissing the menu SHALL NOT change document state or invalidate derived caches.

#### Scenario: Selecting visual text does not open a floating toolbar
- **WHEN** the automatic toolbar preference is off and the user creates a non-empty, exactly mapped prose selection in Visual Edit
- **THEN** the selection remains visibly highlighted without automatically showing a floating formatting toolbar over the document
- **AND** the document content remains unobscured until the user explicitly invokes a context menu or another editor surface

#### Scenario: Right-click exposes all selection formatting actions
- **WHEN** the user right-clicks the Visual Edit block that completely owns an exactly mapped non-empty selection
- **THEN** the context menu shows Bold, Italic, Inline Code, and Link in a distinct formatting group
- **AND** block transforms and operations that are valid for the same target remain reachable in that menu

#### Scenario: Keyboard context invocation exposes the same actions
- **WHEN** an exactly mapped non-empty selection is owned by the keyboard context-menu target in Visual Edit
- **THEN** the keyboard-invoked context menu exposes the same selection formatting group as pointer invocation
- **AND** keyboard navigation can reach and invoke each enabled formatting action

#### Scenario: Context-menu action formats visual text atomically
- **WHEN** the user invokes Bold, Italic, or Inline Code from the selection formatting group
- **THEN** the corresponding canonical Markdown markers are changed through one semantic command
- **AND** one Undo restores the prior source and selection

#### Scenario: Context-menu link action opens the exact link editor
- **WHEN** the user invokes Link for an exactly mapped non-empty selection
- **THEN** the existing source-backed link editor opens with that selection as the proposed label
- **AND** canceling the link editor leaves source, version, history, dirty state, and derived-cache identity unchanged

#### Scenario: Unrelated or ambiguous selection does not expose unsafe actions
- **WHEN** the context-menu target does not completely own the active selection, or the selection crosses an ambiguous, conservative, math, or source-island boundary
- **THEN** the menu does not expose selection formatting actions for that range
- **AND** valid block operations and raw source editing remain available without collapsing or mutating the selection merely to open the menu

#### Scenario: Stale selection target is rejected
- **WHEN** the document version, exact selection, or safe source ownership changes after the context menu opens but before a formatting action is dispatched
- **THEN** the action is rejected and the stale menu closes without guessing a mutation
- **AND** no additional source, history, dirty-state, or derived-cache change is introduced

#### Scenario: Selection context-menu lifecycle is presentation-only
- **WHEN** the user opens, navigates, repositions, or dismisses a selection-aware Visual Edit context menu without confirming an action
- **THEN** canonical Markdown, document version, exact selection, history, dirty state, and derived-cache identity remain unchanged

#### Scenario: Selection toolbar formats visual text
- **WHEN** the user selects exactly mapped prose in Visual Edit and invokes Bold, Italic, or Inline Code from the contextual controls
- **THEN** the corresponding canonical Markdown markers are changed through one semantic command
- **AND** one Undo restores the prior source and selection

#### Scenario: Table cell selection is format-safe
- **WHEN** the user selects a non-empty range fully inside one Visual Edit table cell and invokes Bold from the contextual controls
- **THEN** only that cell’s selected bytes are wrapped
- **AND** one Undo restores the prior source and selection

#### Scenario: Ambiguous selection stays conservative
- **WHEN** a selection crosses an ambiguous or source-island boundary, or crosses a GFM table cell boundary
- **THEN** Markion does not present an unsafe contextual mutation for that range
- **AND** raw source editing remains available

#### Scenario: The context menu remains available with the automatic toolbar enabled
- **WHEN** the automatic toolbar is enabled and the user opens a selection-aware context menu
- **THEN** the context menu exposes the same selection formatting actions
- **AND** the automatic toolbar yields to the open menu

### Requirement: Anchored automatic Visual selection toolbar
When the selection formatting toolbar preference is enabled and Visual Edit owns a non-empty selection accepted by the existing exact selection-format target, the editor SHALL offer a compact automatic toolbar for Bold, Italic, Inline Code, and Link next to the selected text that is visible in the editor. It SHALL use the current shaped selection, prefer placement immediately above the first visible selected line, and flip below the visible selection when needed to fit the editor. It SHALL be hidden when disabled, when the selection is offscreen or the viewport has no adjacent space, while dragging, after a document mutation until selection changes, and whenever an incompatible overlay is active. Existing context-menu formatting actions SHALL remain available regardless of the preference. Every toolbar action SHALL revalidate document version, exact selected range, and block identity before dispatch and SHALL use the existing canonical command path.

#### Scenario: Default editing from the context menu
- **WHEN** the toolbar is disabled and the user finishes selecting exactly mapped Visual prose
- **THEN** the selection remains highlighted and the context menu still offers its formatting actions

#### Scenario: Selection shows nearby formatting
- **WHEN** the toolbar is enabled and the user finishes selecting exactly mapped Visual prose or text within one eligible table cell
- **THEN** Bold, Italic, Inline Code, and Link appear beside the visible highlight without changing document layout or state
- **AND** invoking an action performs the same single source-backed mutation as the corresponding context-menu action

#### Scenario: Placement follows visible selection
- **WHEN** a selection wraps, is far from the row origin, or moves relative to a viewport edge
- **THEN** the toolbar follows the visible selected line geometry and avoids the selected text when adjacent space is available
- **AND** the toolbar hides when no selected text remains visible

#### Scenario: Toolbar lifecycle is non-mutating and stale-safe
- **WHEN** the toolbar appears, is positioned, or is dismissed without a command
- **THEN** document text, selection, version, dirty state, history, and derived cache identity remain unchanged
- **WHEN** the captured selection becomes stale before activation
- **THEN** no formatting mutation occurs
