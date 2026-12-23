# Native macOS save verification

## Environment

At the start of testing on 2026-12-23 local and remote main both resolved to `01eb56dc`. They advanced to `793d0507` during verification. The Apple Silicon Mac ran macOS 27.2.1. A locked development build produced the same SHA-256 as the running executable copied before the build. Separate profiles kept the controlled saves out of the original session. The original process was inspected with permission. No save was submitted in that process.

## Folder selection in main

The original terminal-launched instance had a save sheet pointing to Coding. Save and Cancel were enabled. Markion was waiting for events in AppKit. Selecting the Downloads subfolder and then selecting Coding from Recent Places succeeded through accessibility actions. With the pointer inside the panel the macOS open/save service approached 100% of one CPU core over the location menu, the folder list and Cancel. Moving it outside reduced load. A service sample showed 98 of 98 main-thread samples passing through `remote_context_notify` and `resetCursorRects`. Cancellation dismissed the sheet, returned focus to the editor and preserved the source file byte-for-byte.

To reproduce in isolation, open a disposable Markdown file from a Downloads subfolder, expand Save As, click the location menu, then click Coding in Recent Places. Leave the sheet open with the pointer above it. Compare against choosing the menu item via its accessibility action. Monitor both the editor and its own open/save service. Check for a real destination file and session update after clicking Save.

- A terminal-launched copy of main showed increasing service load after the physical menu selection. Two separate clicks at the enabled Save button left the sheet open and no destination appeared. Invoking the same button via its accessibility action saved all 29 bytes.
- Short tests could pass. Selecting Coding via the home directory, a column, double click, the location menu or Go to Folder all succeeded in other runs. A 5,804-byte test copy matched after mouse and keyboard saves. A newly named Chinese file saved in a subdirectory. In a disposable Git repository the first save after Escape and a subsequent named save matched the expected bytes. The staged entry and index tree were unchanged.
- A minimal Swift application using only an AppKit window and save sheet also showed repeated cursor-region updates after the physical menu selection. A larger panel, switching view mode and disabling window animation did not reliably stop the work. That narrows the pointer issue to the native picker interaction on this Mac. The underlying OS defect is undetermined. Coding was writable.

## Save completion after a native selection

A separate fresh main bundle launched by Launch Services blocked after confirming a save into Downloads. The selected file already contained all 29 expected bytes. A recovery snapshot remained and the session had no saved path. The privacy log recorded a pending Downloads folder request. All 90 main-thread samples collected about 47 seconds after confirmation showed the parent directory open after atomic publication. The test instance was terminated after verifying the file.

With directory sync queued, a fresh identity triggered the same privacy request. The UI returned to the named document before the system logged its decision about three seconds later. The session recorded the path, recovery was empty, the file matched, and subsequent main-thread sampling showed the ordinary event loop. The test automation made no privacy decisions. The same build saved by clicking Coding and then using Go to Folder to save to a subfolder. Both files matched. A deterministic test also holds the directory open pending, allows a second save and simulates denial.

The directory change addresses a stall after confirmation. The native pointer problem was still observable with that change alone.

## Local path entry

A terminal-launched build with the independent File command was tested at the original sheet size of 880 × 448 points. From the Downloads subfolder a physical click selected Coding in Recent Places. Escape closed the system browser. The new command showed a focused, local text field containing the original path. The existing file was rejected and remained byte-identical. A relative path produced editable validation feedback without creating a file. Escape returned to the same document. Reopening the command, entering a home-relative path under Coding with a Chinese filename and no extension, then clicking Save created the expected Markdown file. The title and session both reflected the new path. The source and destination matched the 29-byte fixture. The open/save service was idle during local path entry.

## Repeat on main at `793d0507`

The clean locked build was launched from the terminal in a separate profile. The location menu in the 880 × 448 sheet was used to select Coding from Recent Places. After leaving the sheet open and switching to another test window and back, hit testing over Save, Cancel and the location menu identified the sheet itself. Two clicks at Save left the sheet open and created no file. This observation does not establish that switching windows caused the problem.

In the very same instance, moving the pointer outside, pressing Escape, reopening Save As with Shift-Command-S, typing `/Users/willm/Coding/` via Shift-Command-G and pressing Return navigated to the right directory. After checking the filename, a second Return completed the save. All 29 bytes matched the fixture and the session reflected the path.

The patched terminal build opened the same location menu. After Escape, using File → Save to New Path and clicking Save with a Chinese filename under `~/Coding/` produced the expected file with an automatic `.md` extension. All 29 bytes matched and the session reflected the new path. The application bundle below was built from the same patched revision.

## Automated checks

`cargo test --workspace --locked --no-fail-fast --jobs 4` passed 2,721 tests on the patched `793d0507` tree with 5 existing ignored integration tests. Coverage includes a competing creation without any Git wait, normalized collisions, aliases, invalid destinations, failed file sync, pending directory permissions and a second save during that delay. Formatting and strict change validation passed. Windows GUI behavior was outside this macOS retest.

The final locked build was also tested as a separate locally signed app. From an edited untitled note, cancel the system sheet, open the in-window application menu, choose File → Save to New Path, paste the destination and press Return. The first save matched all 29 bytes. Appending more text and using Command-S produced the expected 45 bytes. Restarting reopened the saved file with all 28 characters, the session selected the correct file and the recovery folder was empty. The native panel may still drop pointer input. The local command bypasses that interaction and only creates new files.
