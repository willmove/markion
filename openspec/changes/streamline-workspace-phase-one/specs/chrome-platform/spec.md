## MODIFIED Requirements

### Requirement: Persistent document context in the status bar
The status bar SHALL retain save-state and transient operation feedback while also presenting a compact persistent context for the active tab. The status-bar feedback region SHALL NOT repeat the Markion brand, the active tab's file name, or the unsaved-changes `*` suffix; those belong to the native window title. The status bar SHALL keep a visible character-count control for text documents. Compact chrome SHALL allow expansion and collapse of the remaining details. Standard chrome SHALL show details when space allows. All details SHALL remain accessible at constrained widths. The detailed context SHALL include the active document's character count and word count, the one-based line and column of the active caret whenever an editing surface is present, and the current named Git branch when a repository can be resolved from the active document or workspace. Character count SHALL count Unicode scalar values, including whitespace and line breaks, and word count SHALL count contiguous non-whitespace sequences. Every new user-visible label SHALL use the active interface language. Document metrics SHALL reuse per-document-version derived state, and Git discovery or refresh SHALL NOT perform filesystem or process work on the render or typing path.

#### Scenario: Active document metrics are always visible
- **WHEN** an active tab displays a document in any view mode
- **THEN** the status bar shows its character count and makes its word count available
- **AND** editing the document updates both values from the new document version

#### Scenario: Counts have defined Unicode and whitespace semantics
- **WHEN** a document contains non-ASCII text, emoji, whitespace, and line breaks
- **THEN** the character count equals the number of Unicode scalar values in the complete source
- **AND** the word count equals the number of contiguous non-whitespace source sequences

#### Scenario: Editing modes show the active caret position
- **WHEN** the active view mode is Edit, Visual Edit, or Split Preview
- **THEN** the detailed status context shows the active caret's one-based logical line and Unicode-scalar column
- **AND** a non-empty selection reports the position of its active caret end rather than always reporting the selection's lower offset

#### Scenario: Read mode omits caret position
- **WHEN** the active view mode is Read and no editing caret is presented
- **THEN** the detailed status context omits the line-and-column item
- **AND** the character count, word count, and any available Git branch remain accessible

#### Scenario: Named Git branch is shown for repository-backed context
- **WHEN** the active saved document belongs to a Git working tree with a named branch
- **THEN** the detailed status context shows that branch name
- **AND** the active document's nearest repository takes precedence over a broader workspace repository

#### Scenario: Unsaved document uses an established workspace
- **WHEN** the active document has no filesystem path but the user has established a workspace inside a Git working tree with a named branch
- **THEN** the detailed status context shows the workspace repository's branch name

#### Scenario: Unavailable branch is omitted without replacing feedback
- **WHEN** neither the active document nor established workspace belongs to a Git repository, Git HEAD is detached, or repository metadata cannot be read
- **THEN** the Git branch item is omitted
- **AND** the status bar continues to show document metrics and existing transient operation feedback without surfacing the lookup failure as an operation error

#### Scenario: Branch context follows repository changes
- **WHEN** the active document or workspace changes, or the repository switches to another named branch while Markion remains open
- **THEN** the persistent status context eventually refreshes to the branch for the current context
- **AND** a stale lookup result from an earlier document or workspace is not displayed

#### Scenario: Switching tabs updates all document context
- **WHEN** the user activates a different tab
- **THEN** counts and caret position immediately describe the newly active tab
- **AND** the Git branch item resolves from the newly active tab or its workspace fallback

#### Scenario: Persistent context coexists with transient feedback
- **WHEN** a save, export, search, formatting, error, or other existing operation updates the transient status message
- **THEN** that feedback remains visible in the status bar alongside the persistent document context
- **AND** the status bar remains a single compact row without overlapping or wrapping its items

#### Scenario: Context labels follow the active language
- **WHEN** the active interface language changes
- **THEN** the character, word, branch, line, and column labels are rendered through the localization catalog in the selected language
- **AND** document text and the branch name are displayed verbatim rather than translated

#### Scenario: Status rendering preserves typing-path caches
- **WHEN** the document is rendered repeatedly without a text-version change, or only the caret moves
- **THEN** the status bar reuses the cached document metrics for that version
- **AND** caret-only changes do not invalidate Markdown-derived state
- **AND** Git discovery and refresh do not run synchronously during rendering or text input

#### Scenario: Status feedback omits document identity
- **WHEN** the active tab has a file name and optional unsaved changes
- **THEN** the status-bar feedback region does not contain the Markion brand prefix, that file name, or the unsaved-changes `*` suffix
- **AND** save-state tokens and transient operation messages remain visible in that region

#### Scenario: Draft, destination and conflict are distinguishable
- **WHEN** an untitled tab is clean or has a recovery snapshot
- **THEN** it is presented as a draft and SHALL NOT be described as saved to a destination
- **AND** a named tab distinguishes unsaved edits, saved content and a missing or modified disk file even after undo
- **AND** the destination state remains separate from synchronization and operation feedback

#### Scenario: Optional tools do not crowd the writing row
- **WHEN** synchronization is unconfigured and AI is disabled and idle
- **THEN** their setup buttons are absent from the status row and setup remains available elsewhere
- **AND** a connected workspace retains synchronization actions and running AI tasks remain reachable
