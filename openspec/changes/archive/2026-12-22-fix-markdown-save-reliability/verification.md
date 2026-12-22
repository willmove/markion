# Save reliability checks

## Reproduction on 2026-12-22

- Tested macOS 27.2.1 on Apple Silicon. The installed 0.8.0 process was waiting in the AppKit event loop with a system save sheet attached. Escape dismissed the sheet and preserved the dirty tab. The editor behind the modal sheet could not receive clicks. A total event-loop hang was not reproduced.
- Starting at the filesystem root with an open folder, a new note suggested Macintosh HD. Manually selecting a writable folder allowed a save. The previous macOS dialog adapter appended the suggested name to a directory URL and raised the window to the display shielding level. The effect of window level alone was not isolated.
- In an isolated profile, initialized a disposable Git repository with a committed note, staged a change to it and recorded an interrupted commit with matching HEAD and index tree. A copy of the installed executable refused to save a new sibling note and displayed “未命名文档 · 已修改 | 备份与同步正在更新当前工作区”. No destination appeared. The same text saved successfully outside the repository. This is one confirmed cause of the status message. An active update could also trigger it.

## Retest

- With the same journal, index, source text and destination, the corrected build started in the repository and saved the new note. Escape returned to the document. Reopening Save As and confirming a Chinese filename with Return produced a second file. Both matched the outside copy byte for byte. The original staged file, Git index tree and journal remained unchanged.
- Checked Save, Cancel, Escape and Go to Folder, including a Chinese subfolder and filename. Native text fields accepted Unicode values and the note stayed intact. Automated Command-A and Command-V did not reliably reach the picker, including in a separate AppKit-only control. Physical keyboard paste and a Windows desktop session remain unverified.
- Regression coverage includes stale requests, switched tabs, file creation races, timeout, named-file conflicts, close and quit, and recovery before and after restart. The workspace suite runs against the working tree. The private macOS preview uses only the save changes on top of the 0.8.0 publication commit with a separate application identity and profile.

## Contention and path aliases

- A delayed Git status query exposed a second failure mode. AppKit returned a path under `/tmp` while Git registered the same directory under `/private/tmp`. A lexical lookup could miss this repository. The picker now resolves the directory before returning a path, preserving the final component.
- With the query still running, Save displayed “正在等待同步，稍后会自动重试保存…”. Once the query completed, the selected filename appeared without a second prompt. The saved bytes matched the original. Confirming replacement of the protected staged file in the system panel was refused by the editor, preserving the working file, index tree and journal.
- A longer delay exceeded the five-second limit. The editor reported that the note was unsaved, kept its dirty tab and recovery snapshot, and never wrote to the expired destination after Git finished. Choosing Save in the close prompt then wrote identical content to another name and closed the tab. The successful save removed the recovery snapshot.

## Windows build checks

- Rust 1.100.1 checked the Git synchronization crate and its tests for `x86_64-pc-windows-msvc`.
- The same toolchain checked the desktop binary and its tests for `x86_64-pc-windows-gnu` using Zig and LLVM for cross-compilation. These checks did not run the Windows GUI or link a Windows installer.

## Automated results

- `cargo test --workspace --locked --no-fail-fast --jobs 3` completed with 2,692 passing tests, no failures and five pre-existing ignored integration tests for external document tools or live network checks.
- `cargo fmt --all -- --check`, `git diff --check` and `openspec validate fix-markdown-save-reliability --strict` passed.
- Before archiving, ordinary OpenSpec validation passed all 140 items. Strict validation of the full repository flagged 80 existing items, with 393 long-requirement warnings and one unrelated export change using an unrecognized delta heading.
- After archiving, all 139 current items passed ordinary validation. A comparison of the full strict diagnostics found no additions or removals.
- Launched the separately signed, optimized Apple Silicon preview from its installed location with a temporary home directory. Cancel preserved the new document. A subsequent Save As with a Chinese name and a second document saved at quit both matched their expected UTF-8 bytes. The process exited, and the staged entry and journal were unchanged.
