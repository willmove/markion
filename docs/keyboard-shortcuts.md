# Keyboard Shortcuts

Markion's keyboard shortcuts are registered with platform-aware modifiers. On Windows and Linux the primary modifier is **Ctrl**; on macOS it is **Cmd** (⌘). In the tables below, `Ctrl` stands for that platform modifier. Bindings that include `Alt` use **Option** (⌥) on macOS.

> Menu actions can be rebound in **Preferences → Shortcuts**, or by editing the `[shortcuts]` table in `config.toml` (action id → GPUI keystroke string). Core text and structured-selection navigation keys are fixed, and Ctrl+Left stays reserved for word navigation. The bindings shown here are the defaults.

## Notation

| Symbol | Meaning |
|---|---|
| **Ctrl** | `Ctrl` on Windows/Linux, `Cmd` (⌘) on macOS |
| **Alt** | `Alt` on Windows/Linux, `Option` (⌥) on macOS |
| **Shift** | `Shift` |
| `+` | hold the keys together |

## File

| Action | Shortcut |
|---|---|
| New document | Ctrl+N |
| Open document | Ctrl+O |
| Open folder | Ctrl+Shift+O |
| Save | Ctrl+S |
| Save As | Ctrl+Shift+S |
| Preferences | Ctrl+, |
| Quit | Ctrl+Q |

## Tabs

| Action | Shortcut |
|---|---|
| New tab (empty) | Ctrl+Shift+N |
| Open file in new tab | Ctrl+T |
| Close tab | Ctrl+W |
| Next / previous tab | Ctrl+Tab / Ctrl+Shift+Tab |

## Text formatting

| Action | Shortcut |
|---|---|
| Bold | Ctrl+B |
| Italic | Ctrl+I |
| Inline code | Ctrl+Shift+` |
| Insert link | Ctrl+K |
| Insert image | Ctrl+Shift+I |
| Paragraph | Ctrl+0 |
| Heading 1–6 | Ctrl+1 through Ctrl+6 |
| Bulleted list | Ctrl+Shift+] |
| Numbered list | Ctrl+Shift+[ |
| Task list | Ctrl+Shift+X |
| Quote | Ctrl+Shift+Q |
| Code block | Ctrl+Shift+K |
| Format code block | Ctrl+Alt+L |
| Indent | Tab |
| Outdent | Shift+Tab |

## Editing

| Action | Shortcut |
|---|---|
| Undo | Ctrl+Z |
| Redo | Ctrl+Y / Ctrl+Shift+Z |
| Cut / Copy / Paste | Ctrl+X / Ctrl+C / Ctrl+V |
| Select current block / whole document | Ctrl+A (press repeatedly) |
| Move by word | Alt+Left / Alt+Right on macOS; Ctrl+Left / Ctrl+Right on Windows/Linux |
| Select by word | Alt+Shift+Left / Alt+Shift+Right on macOS; Ctrl+Shift+Left / Ctrl+Shift+Right on Windows/Linux |
| Delete previous / next word | Alt+Backspace / Alt+Delete on macOS; Ctrl+Backspace / Ctrl+Delete on Windows/Linux |
| Select to line start / end | Shift+Home / Shift+End |
| Page up / down | PageUp / PageDown |
| Select page up / down | Shift+PageUp / Shift+PageDown |
| Line start / end | Home / End |
| Enter / leave visual block selection | Esc (after closing an open overlay) |
| Extend block or cell selection | Shift+Arrow keys |
| Move selected visual blocks / subtrees | Ctrl+Shift+Up / Ctrl+Shift+Down |
| Extend a visual cell rectangle | Shift+click; drag across cells; Alt+click starts a cell selection |
| Add a body row from the final visual table cell | Tab |
| Insert an in-cell hard break in Visual Edit | Shift+Enter |

Right-click preserves the current exact text/content selection; block commands target the clicked block. Row and Column open separate hover flyouts, and Image Properties edits URL/alt/title without revealing raw Markdown. In-cell Shift+Enter inserts `<br>` as one undoable edit.

Click a visual block grip to select its complete source unit; Shift+click another grip to extend. Drag any selected grip to move the whole selection. Table row and column grips select their corresponding cells and expose the structural menu. Delete clears selected cells while retaining the table structure; Ctrl+C copies TSV and HTML, and Ctrl+V pastes a matrix. A table's own grip opens whole-table commands such as Copy, Cut, Equalize Column Widths, Wrap in Quote and an Insert Below flyout.

Ordinary code blocks stay expanded by default. With **Allow code folding in Visual Edit** on (**Preferences → Appearance**, Code blocks), they provide a Fold code / Expand code control; navigation into a folded payload expands it.

## View

The mode control selects Visual, Source, Split or Read directly. The adjacent Read
action remembers the current editing mode. Return to editing restores the text
selection unless you deliberately jumped elsewhere. The View menu retains one
Source / Split command. Mode changes do not add undo entries.

In an open application menu, move with ↑ and ↓. Use → to open a submenu,
← to go back, Enter to choose and Escape to dismiss. In Visual Edit,
Shift+F10 opens the context menu. The first group applies to selected text.
The named block submenu applies to the block under the pointer. The ordinary
block handle includes H6. The context menu and slash insertions stop at H5.

| Action | Shortcut |
|---|---|
| Cycle view mode (Edit → Visual Edit → Split → Read) | Ctrl+Shift+V |
| Quick Open (files, `>` commands, `#` headings) | Ctrl+P |
| Toggle Source / Split Preview (enters Source from Visual Edit or Read) | Ctrl+/ |
| Visual Edit mode (WYSIWYG-first, source-backed) | Ctrl+E |
| Read mode (preview only) | Ctrl+R |
| Toggle sidebar | Ctrl+Shift+B |
| Toggle focus mode | F7 |
| Toggle typewriter mode | F8 |
| Toggle code line numbers | Ctrl+Shift+4 |
| Cycle theme | Ctrl+Shift+T |

Use **View → Immersive Writing** or the four-corner button to hide the surrounding panels. Click **Exit writing mode** or press Esc to return. Active composition, dialogs and Find handle Esc first. F7 and F8 keep their separate functions.

**Quick Open** uses Cmd+P on macOS. If a saved binding already uses this key, choose **View → Quick Open** and assign a free key in Preferences. Ctrl+Shift+P (Cmd+Shift+P on macOS) still exports PDF. Search by name or path. Use ↑ and ↓ to move, ↑ from the first match to reach the last, Enter to choose and Esc to cancel after finishing or cancelling input composition. Search `>Go back` to return to an earlier reading position in a still-open tab.

## Inside Preferences

| Action | Shortcut |
|---|---|
| Focus search from the panel | Tab or Ctrl+F (⌘F on macOS) |
| Choose the next or previous match | ↓ / ↑ or Tab / Shift+Tab |
| Open the selected result | Enter |
| Switch tabs while the panel has focus | ← / → |
| Clear the search, then close Preferences | Esc |

## Sidebar — Files panel

| Action | Shortcut |
|---|---|
| Toggle file tree | Ctrl+Shift+F |
| Focus file-tree search | Ctrl+Alt+F |
| Clear file-tree search | Esc |
| Refresh file tree | F5 |
| New file in tree | Ctrl+Alt+N |
| New folder in tree | Ctrl+Alt+Shift+N |
| Rename tree entry | F2 |
| Delete tree entry | Ctrl+Shift+Delete |
| Open clicked file in a new tab | Ctrl+click (Cmd+click on macOS) |

## Sidebar — Outline panel

| Action | Shortcut |
|---|---|
| Toggle outline | F6 |

## Find & replace

Find, Replace, Find Next and Find Previous are under **Edit** in the desktop and native menus.
Quick Open uses the same action identities. Existing overrides continue to apply. The
read-only preview can search rendered content without offering replacement there.

| Action | Shortcut |
|---|---|
| Find | Ctrl+F |
| Replace | Ctrl+H |
| Find next / previous | F3 / Shift+F3 |
| Next / previous while a search field is focused | Enter / Shift+Enter |
| Move between available Find/Replace fields | Tab / Shift+Tab |
| Close Find/Replace | Esc |

Find searches authored Markdown in Edit, Visual Edit, and Split modes. In Read mode it searches only the rendered visible text (for example, a link label but not its hidden destination). Invoking Replace in Read mode keeps the query, replacement value, options, and requested Replace form, but presents Find-only controls because rendered content cannot be mutated; the Replace row returns when an editable mode is restored. Editing shortcuts such as Backspace, Delete, Cut, Paste and text formatting leave the document unchanged in Read mode.

## Tables

| Action | Shortcut |
|---|---|
| Format table (align columns) | Ctrl+Shift+M |
| Add row | Ctrl+Alt+Enter |
| Delete row | Ctrl+Alt+Backspace |
| Move row up / down | Ctrl+Alt+Up / Ctrl+Alt+Down |
| Add column | Ctrl+Alt+Right |
| Delete column | Ctrl+Alt+Left |

## Export

| Action | Shortcut |
|---|---|
| Export to HTML (styled) | Ctrl+Shift+H |
| Export to plain HTML | Ctrl+Alt+Shift+H |
| Export to PDF | Ctrl+Shift+P |
| Export to LaTeX | Ctrl+Shift+L |
| Export to DOCX | Ctrl+Shift+D |
| Export to PNG | Ctrl+Shift+G |
| Export to JPEG | Ctrl+Alt+Shift+G |

## Help

| Action | Shortcut |
|---|---|
| Markdown Reference | F1 |

---

## Notes

- The default view mode is **Visual Edit**. Use Ctrl+Shift+V to cycle through Edit → Visual Edit → Split → Read. Ctrl+/ toggles Edit and Split and enters Edit from Visual Edit or Read. Ctrl+E selects Visual Edit and Ctrl+R selects Read. The adaptive preview width preference controls Read mode.
- **Open documents in current tab** is off by default. When enabled in File → Preferences, Markion can reuse an image tab, an empty draft or an unmodified document. A dirty document is never silently replaced. Ctrl+click in the file tree always opens a new tab.
- Focus mode dims paragraphs outside the current one; typewriter mode keeps the cursor line vertically centered.
- A few bindings combine `Ctrl` with an `Alt` modifier (for example Ctrl+Alt+N for "new file in tree"); on macOS these are **Cmd+Option**.
- If a binding does not behave as expected, check whether your window manager or OS has reserved it.


## Backup and Sync

The Backup and Sync menu and status-bar entry expose the ordinary actions. They have no default bindings, avoiding conflicts with document editing; assign them in Preferences → Shortcuts. Technical actions live under **Backup and Sync → Advanced Git Tools**.

| Action | Action ID |
|---|---|
| Backup and Sync status | `show-git-sync` |
| Sync Now | `sync-now` |
| Commit Locally | `commit-locally` |
| Check Remote | `check-remote` |
| Pull Updates | `pull-updates` |
| Push Commits | `push-commits` |
| Choose Note Versions | `resolve-git-conflict` |

Backup and Sync buttons support keyboard focus and Enter/Space. In connection settings, Tab/Shift+Tab move between text fields, Enter saves, and Escape closes the form. Editing a combined note version happens in a separate ordinary editor tab; marking it resolved is explicit.

The **Create local version** composer is available under **Advanced Git details → Changes** and has no separate global action ID or default shortcut. Focus its commit-message field to type, use the selectable file rows to choose whole paths, and activate **Create version** with Enter/Space. **Version history** is available from the File menu and file/tree/tab context menus. Its **Compare with current**, **Restore in editor**, and **Save a Copy** controls are likewise keyboard-focusable.
