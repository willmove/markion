# Desktop commands and ownership

The reference is c2900bb6. Columns describe the in-window controls. Platform menu equivalents keep native text-field routing. Quick Open takes its command names, enabled handlers and effective bindings from the installed catalog. A missing binding leaves the shortcut column empty. See [default bindings](../../keyboard-shortcuts.md) and the override and collision tests in `src/app/tests.rs`.

| Entry | Baseline | Revised route | Target and refusal conditions |
| --- | --- | --- | --- |
| File | New/open/import, save, sync, Git, tabs, preferences | Same groups | Active tab, chosen folder or explicit path. A draft needs a path, a conflict requires a decision. No second import while busy |
| Edit | Undo/redo, clipboard, select all | Also Find, Replace and previous/next match | Focused field or document. Require history for undo/redo, writable scope for edits and an exact range for copying |
| View | Quick Open, mode, panes, writing aids, line numbers, search, theme | Search moves to Edit. Direct mode and Read controls in window | Active content kind. Images, source-only and diagram files keep their limits |
| Paragraph | Text, heading depth, lists, quote, fence and table actions | Same actions | Editable complete units. Header, last-column and nested-range checks still apply |
| Format | Inline styles, link, formula and image tools | Same actions | Exact writable inline range or mapped object. No arbitrary cross-cell formatting |
| Export | Documents, web, images, assets, publishing | Same action identities | Snapshot of active content. Require supported format, valid destination and available backend |
| Help | Updates, syntax, examples, issues, documentation and about | Same action identities | Application or new example. No implicit replacement of unsaved work |
| Text context | 20 structural actions before selection | Clipboard/inline first, named block child, Insert last | Selection A for editing, captured B for block commands. Recheck version, identity and range before any clipboard or document effect |
| Grip | H1–H5, lists, inline settings, moves, template insertion, duplicate and delete | Direct H6 for ordinary prose, specialized controls first | One captured unit. Top/bottom moves need a neighbor. Templates never overwrite authored text |
| Insert | 13 block choices, five callouts, link, formula and image | 21 choices retained, H1–H5 | Reuse an empty paragraph or insert after the complete target. No transform |
| Cell / table | Separate row and column groups, table grip | Selection, Row, Column, whole table | Exact matrix and clicked axis. Equalize and quote wrapping require an eligible table. A containing quote owns a whole-unit change |
| Image, code, diagram and math | Shared structural menu | Typed object actions | Exact object, resource availability and supported formatter. Upload needs explicit invocation |
| Source, Read, Split | Source clipboard, read-only selection and links | Supported Read position can resume editing | Never mutate in preview. Ambiguous source mappings cannot jump |
| File tree and tabs | Open, reveal, paths, rename, delete, close | Named target and separated destructive actions | Clicked item, not necessarily active. No draft path, stale target or silent discard of a dirty tab |

The executable catalog checks are `desktop_menu_catalog`, `context_top_level_block_controls_and_bottom_insertion_are_reachable`, `visual_table_grip_menu_filters_commands_and_inserts_below` and `shortcut_registry_ids_are_stable_unique_and_fully_catalogued`. Related changes cover compact chrome, per-user selection toolbar, guarded grip input, insertion below and table ownership.

## Pilot and migration

The shared menu row was tested before moving commands (48 passed, one ignored).
The grouped version then passed 1,167 desktop tests with three ignored on Windows.
The original handlers remain authoritative for edits and clipboard access.
The host checks the live menu, document instance/version, range and structured selection.
The pilot has no preference field or disk migration. Reverting the two call sites
leaves the document and command bindings untouched. Performance figures concern
the complete application builds, with no separate time attributed to the row alone.

## Baseline environment

Windows 11 Pro 10.0.26300, Intel Core Ultra 9 285H, 16 logical processors,
31.4 GiB visible RAM, Intel Arc 140T and NVIDIA RTX 5060 Laptop adapters.
Windows reported 144 and 60 Hz displays. The active GPU and physical panel
were not isolated. The uninstrumented c2900bb6 release was 75,687,936 bytes.
See [baseline](base.md). The disposable instrumented export has a different size.
Tests use synthetic text, isolated AppData, a visible GPUI render loop and no user files.
Single input waits for settling, continuous and dense request 20 ms and 5 ms gaps.
The two scroll steps drive the list directly. They exercise frame production, not physical
trackpad or wheel delivery. A frame callback and a caret paint do not measure display scanout.
Independent background compilation can introduce jitter.
