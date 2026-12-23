# reliable-file-persistence Specification

## Purpose
Protect document contents through atomic saves, external-change checks, durable recovery, and coordination with Git worktree mutations.

## Requirements

### Requirement: Document saves SHALL be atomic and failure-safe
Saving or saving as Markdown SHALL write a same-directory temporary file and atomically replace the destination. A failed write, flush, or replacement SHALL leave the previous destination content intact where the platform permits, SHALL clean up temporary files, and SHALL retain the document's prior path and dirty state.

#### Scenario: Existing file is replaced atomically
- **WHEN** a named document is saved successfully
- **THEN** the destination contains the complete current UTF-8 source
- **AND** no partial content or temporary file remains

#### Scenario: Save fails before replacement
- **WHEN** the temporary write or flush fails
- **THEN** the existing destination remains unchanged
- **AND** the document remains dirty and reports the error

### Requirement: Saves SHALL detect conflicting external modifications
Each named document SHALL remember the identity of the disk content it opened or last saved. Before any explicit or automatic save, Markion SHALL compare the current destination with that identity and SHALL refuse an ordinary write when content changed or disappeared externally. A metadata-only touch with identical bytes SHALL NOT create a conflict.

#### Scenario: Dirty document changed externally
- **WHEN** the on-disk bytes change after a document is opened and the in-memory document also has unsaved edits
- **THEN** ordinary save and autosave do not overwrite the external bytes
- **AND** the user is offered Reload, Overwrite, and Save a Copy actions

#### Scenario: Metadata changed but content is identical
- **WHEN** file metadata changes while the on-disk bytes remain identical to the last known content
- **THEN** the next save proceeds without presenting a false conflict

### Requirement: Recovery snapshots SHALL preserve dirty work without overriding newer disk content
Every dirty tab SHALL maintain an atomically replaced recovery snapshot with enough original-path and disk-identity metadata to evaluate it on restart. Successful durable saves and intentional discards SHALL retire the corresponding snapshot. Startup SHALL restore useful recovery content as dirty in-memory work and SHALL NOT overwrite or silently replace a diverged source file.

#### Scenario: Named dirty tab survives interruption
- **WHEN** the application stops after writing a recovery snapshot but before the document is saved
- **THEN** startup offers or restores the recovered source with its original path context
- **AND** the original disk file is not modified

#### Scenario: Successful save retires recovery
- **WHEN** a document save completes and its disk identity is refreshed
- **THEN** the tab's obsolete recovery snapshot is removed

### Requirement: Recovery inventory SHALL be individually manageable and remain durable
On startup Markion SHALL inventory every recovery snapshot and present readable and unreadable entries in one recovery manager with original-path and disk-relationship context where available. The user SHALL be able to restore or discard each entry independently and SHALL also have Restore All and Discard All actions. An unreadable or unselected snapshot SHALL remain on disk. A restored snapshot SHALL remain durable until a successful document save, explicit discard, or successfully written successor recovery replaces it.

#### Scenario: User restores selected snapshots
- **WHEN** multiple readable recovery snapshots exist and the user restores one entry
- **THEN** only that recovered document is opened or attached to its matching session tab
- **AND** every other snapshot remains available in the manager and on disk

#### Scenario: Restored work survives another immediate interruption
- **WHEN** a recovery snapshot is restored as a dirty document and Markion stops before another autosave
- **THEN** the original recovery snapshot still exists for the next launch
- **AND** it is retired only after a durable save, explicit discard, or durable successor recovery

#### Scenario: Unreadable snapshot is retained
- **WHEN** one recovery file cannot be parsed or read
- **THEN** the manager identifies it as unreadable and does not delete it during Restore All
- **AND** the user may explicitly discard it

#### Scenario: Matching session tab remains unique
- **WHEN** session restore already opened the original path for a recovery entry
- **THEN** restoring that entry replaces and activates the matching clean tab in place
- **AND** no duplicate path-backed tab is created and the disk file remains unchanged

### Requirement: Atomic replacement SHALL preserve destination permissions
When replacing an existing destination atomically, Markion SHALL apply the destination's existing filesystem permissions to the complete temporary file before replacement where the platform exposes those permissions. A permission-copy failure SHALL abort replacement and preserve the old destination. New destinations SHALL retain ordinary platform creation defaults.

#### Scenario: Existing permissions survive save
- **WHEN** an existing Markdown or settings file has non-default supported permissions and is atomically replaced
- **THEN** the new complete file retains those permissions
- **AND** no temporary file remains

#### Scenario: Permission preparation fails
- **WHEN** destination permissions cannot be applied to the temporary file before replacement
- **THEN** the old destination bytes remain unchanged
- **AND** the save reports failure without clearing dirty state

### Requirement: Git worktree mutations SHALL drain every admitted application writer
Before a Git worktree mutation, Markion SHALL block new writes into that repository and wait for previously admitted writes and their completions to settle. Manual/automatic saves, Save As targets, quit-save, file operations, image imports/replacements, exports into the repository and historical-copy writes SHALL use this admission boundary. Git mutation SHALL revalidate disk/buffer identities and preserve required recovery before writing. Disabling future autosave timers alone SHALL NOT satisfy this requirement.

#### Scenario: Autosave is already writing
- **WHEN** an autosave has started its disk write before Git requests exclusive worktree admission
- **THEN** Git waits for that write and its completion to settle before capturing its disk baseline and updating files
- **AND** the old autosave cannot subsequently overwrite the Git result

#### Scenario: Save As or export targets a locked repository
- **WHEN** a save/export from another workspace selects a destination inside a repository being updated by Git
- **THEN** the destination write uses that repository's admission boundary rather than bypassing it because the source document is elsewhere

#### Scenario: User quits during a local Git mutation
- **WHEN** quit-save is requested during checkout or merge file replacement
- **THEN** the app waits for a safe local mutation boundary or records resumable state before admitting saves or exiting
- **AND** it does not require successful completion of a remote upload to preserve local content

### Requirement: Git reconciliation SHALL reject stale external reloads and preserve caches
External-file reads SHALL carry repository operation epochs in addition to document identities/versions when applicable. Results from before a Git mutation SHALL NOT reload afterward. Accepted content updates SHALL pass through checked document lifecycle boundaries, update disk identities, and refresh only affected derived state. Git status-only changes SHALL NOT change document versions, undo state, syntax memoization, or cached text handles.

#### Scenario: Old disk read returns after pull
- **WHEN** a pre-pull external-file read completes after Git installed newer content
- **THEN** its stale repository epoch prevents application of the old bytes or disk identity

#### Scenario: Unrelated open document is unchanged
- **WHEN** Git updates one file and another open document's source bytes are unchanged
- **THEN** only the changed document is reloaded and the unrelated document retains its version and cached derived state

### Requirement: Git deletions and renames SHALL not silently destroy or recreate open content
An unambiguously renamed clean open file SHALL be remapped in place after checked reconciliation. A remotely deleted open file SHALL retain recoverable content in a missing-destination state and SHALL NOT be automatically recreated by save/recovery timers. Ambiguous renames SHALL be treated as explicit deletion/addition. Dirty or externally diverged buffers SHALL not be overwritten by reconciliation.

#### Scenario: Remote deletes an open note
- **WHEN** a safe pull removes a clean note that is open locally
- **THEN** its retained source is available for recovery or Save a Copy and normal autosave does not recreate the deleted path

#### Scenario: Remote renames an open note
- **WHEN** a safe pull identifies an unambiguous rename of a clean open note
- **THEN** the tab is remapped to the new path without altering unrelated tabs

### Requirement: Explicit saves SHALL be ordered with earlier autosaves
In-process document writes to the same destination SHALL serialize the external-change check and replacement. A successful explicit save SHALL leave its current source on disk and no earlier autosave of that tab SHALL subsequently replace it or update its saved identity. A failed explicit save SHALL retain recoverable work and normal external-conflict handling.

#### Scenario: Manual save overlaps an older autosave
- **WHEN** a pending or active autosave captured older text and the user explicitly saves the same tab
- **THEN** a successful explicit save leaves the newer source on disk and the document clean
- **AND** a delayed older completion leaves the disk identity and recovery state of the successful save intact

#### Scenario: An older internal save completes before the manual save
- **WHEN** the older autosave has replaced the destination and its completion has not yet reached the tab
- **THEN** the explicit save can use that internal write as its baseline
- **AND** external changes after that write still produce a conflict

### Requirement: Unrelated recoveries SHALL remain distinct across launches
A tab's first recovery snapshot SHALL have a distinct path from every retained snapshot. Only a tab that owns or restores a snapshot SHALL update that snapshot. Previously written recovery files SHALL remain readable.

#### Scenario: A retained untitled draft survives a new draft's autosave
- **WHEN** an untitled recovery remains in the inventory after restart and an unrelated untitled draft autosaves
- **THEN** each draft is recoverable with its own complete text
- **AND** subsequent autosaves of the new draft update its snapshot without replacing the retained draft

### Requirement: Each external save conflict action has a distinct outcome
Markion SHALL apply only the selected external conflict action to the originating document. Save a Copy SHALL open a destination picker without reloading the file or discarding pending edits. Cancellation SHALL preserve dirty text, undo history and existing recovery data.

#### Scenario: Save a copy of divergent edits
- **WHEN** an external change conflicts with unsaved edits and the user selects Save a Copy and a different destination
- **THEN** the destination holds the local edits and the original file retains the external bytes

#### Scenario: A user cancels either dialog
- **WHEN** the user cancels the conflict prompt or the copy picker
- **THEN** neither file nor local edits are discarded and the user can retry

#### Scenario: Reload and overwrite remain distinct
- **WHEN** the user chooses Overwrite
- **THEN** the local edits replace the disk content
- **AND** only an explicit Reload replaces the edited buffer with the external content

### Requirement: Automatic writes wait for IME completion
While a document has an active nonempty IME marked range, a due autosave SHALL defer capture of the provisional text for the destination and recovery snapshot. After composition ends, normal dirty, delay, generation and conflict checks SHALL still apply.

#### Scenario: Pause then commit a candidate
- **WHEN** the user pauses beyond the save delay with a Pinyin candidate open and then commits
- **THEN** the destination retains its previous bytes during composition and an eligible automatic save writes only the committed result

#### Scenario: Cancel provisional input
- **WHEN** the user cancels composition after a due timer
- **THEN** no provisional string from the pause is saved

### Requirement: Durable replacement with inherited permissions
Atomic replacement SHALL finish writing the temporary file and applying inherited permissions before its final file synchronization and publication. It SHALL avoid a redundant intermediate full sync.

#### Scenario: Replace an existing draft
- **WHEN** a draft with explicit permission flags is saved
- **THEN** the new contents and inherited flags are synchronized before rename and the existing parent synchronization still runs

#### Scenario: Fail before rename
- **WHEN** setting permissions or the final synchronization fails
- **THEN** the previous file survives, the temporary file is removed and the edit remains unsaved

### Requirement: Explicit saves survive short repository updates
A manual save of a named file or a new Save As destination blocked by a running worktree mutation SHALL wait asynchronously for a bounded period and retry with fresh admission. It SHALL report delays and failures, preserve dirty edits and recovery on failure, and abandon stale requests without writing another tab or overwriting an intervening file.

#### Scenario: A new note can be saved after a short update
- **WHEN** the user chooses a new Markdown path inside a temporarily busy repository
- **THEN** no write occurs during the update
- **AND** the same unchanged note saves there after release without a second picker

#### Scenario: The picker returns a directory alias
- **WHEN** the native picker returns a different spelling of a repository directory for a file that does not exist yet
- **THEN** the destination uses the same repository admission as its resolved parent
- **AND** the selected filename remains unchanged by directory resolution

#### Scenario: Destination or origin changes during the wait
- **WHEN** the new destination appears, the tab is closed, replaced, edited or renamed, or a newer save supersedes it
- **THEN** the delayed request cannot replace the new file or write stale content

#### Scenario: A lock persists
- **WHEN** the repository stays busy beyond the wait or the destination is owned by recovery
- **THEN** the user sees actionable feedback and can save elsewhere without losing the draft

#### Scenario: A named destination changes
- **WHEN** a pending ordinary save resumes after Git changes the original bytes
- **THEN** normal external conflict handling still protects the changed destination

### Requirement: macOS saves remain usable during folder access requests
After a synchronized document file has been atomically published on macOS, a delayed or denied request to open its parent for best-effort directory synchronization SHALL leave the editor responsive and allow the completed write to be recorded. File synchronization and external-change checks SHALL remain mandatory. The macOS Markdown save sheet SHALL show how to navigate by path and cancel with the keyboard.

#### Scenario: Folder permission is pending after saving a chosen file
- **WHEN** the selected file was published and opening its containing folder awaits a system privacy decision
- **THEN** the editor can finish the save, display the new filename and accept input while directory synchronization is pending
- **AND** granting or denying folder access does not cause a second document write

#### Scenario: File synchronization fails
- **WHEN** the temporary file cannot be synchronized
- **THEN** the existing destination remains intact, the draft remains dirty and the error reaches the editor

#### Scenario: Pointer navigation is unavailable
- **WHEN** the Markdown save sheet appears
- **THEN** its localized hint identifies Command-Shift-G for direct folder entry and Escape for cancellation

### Requirement: Independent macOS save to a new path
The macOS File menu SHALL offer a save action that accepts a complete path without opening the system file browser. It SHALL share the regular document identity checks, extension handling, Git admission and completion behavior, and SHALL never overwrite an existing entry.

#### Scenario: Save without using the folder list
- **WHEN** the user enters an absolute path or a path under `~/` for a new file in an existing directory
- **THEN** Markion saves the current document at the normalized path and updates its tab and recovery state

#### Scenario: Invalid name, collision or cancellation
- **WHEN** the user enters an invalid path, chooses an occupied name, cancels, or another file appears before publication
- **THEN** the original document and existing files remain intact, and unsaved changes and recovery remain available

### Requirement: Native macOS Save As accepts pointer input after recent folder selection
The macOS Save As panel SHALL let users choose a recent folder and complete or cancel the operation by mouse in the same native panel. Returning to the panel after switching applications SHALL preserve this behavior. Existing files SHALL still require native replacement confirmation.

#### Scenario: Click Save after a pause
- **WHEN** the user chooses a writable recent folder in the location menu, leaves the panel open, then clicks Save once with a new valid filename
- **THEN** the panel closes and the document is saved in that folder with the expected contents
- **AND** the active document and session point to the selected path

#### Scenario: Click Cancel after returning to the application
- **WHEN** the user selects a recent folder, switches away and back, then clicks Cancel
- **THEN** the panel closes, the original document remains active and no destination is created

#### Scenario: Existing destination
- **WHEN** the selected name already exists in the chosen folder and the user clicks Save
- **THEN** the user can decline replacement and the existing file remains unchanged
