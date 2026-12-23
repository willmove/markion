# Native macOS save verification

Tested on Apple Silicon running macOS 27.2.1 on 2026-12-23. The base was main at `793d0507`. The before build included the separate folder-permission fix and direct-path option. All tests below opened the ordinary NSSavePanel. The application contains no event injection or Accessibility API dependency.

## Reproduction and control

- Open an isolated Markdown fixture in a Downloads subfolder. Open Save As. Click the location popup, then Coding under Recent Places. Leave the pointer inside, switch to another test application and back, and click the enabled Save button. The before build kept the sheet open through two clicks and the file never appeared.
- The same input failed in an AppKit-only program using a sheet, a modal panel and a modeless panel. In the sheet control, skipping the location popup or skipping the focus switch allowed the click to complete.
- After the physical menu selection, a system picker service window appeared with the exact bounds of the visible sheet. When that window fell behind the host on reactivation, the host logged mouse down and up, with no successful completion. Changing the key sheet's level while it was stuck restored a working Save click without reopening it.
- Applying the level before presentation, directly ordering the host front, disabling cursor rectangles, resizing and revalidating columns all failed the switched-window test. With activation-scoped ordering the picker service window stayed above the host after returning. On focus loss both went back to the normal level.

## End-to-end checks

| Build and operation | Result |
| --- | --- |
| Terminal build, 880 × 448 native sheet, English UI | After selecting Coding from Recent Places, left the sheet open for about 116 seconds with three application switches. A single Save click closed it. The source and destination matched all 41 bytes and the session pointed to the new destination. |
| Local app bundle, Chinese compact sheet | Cancel after a focus switch preserved the source path and left the destination absent. Save to an occupied name opened the native confirmation. Clicking Cancel there and on the sheet preserved the existing bytes. Selecting Coding again with the destination vacant and clicking Save once wrote the expected 38 bytes and updated the session. |
| Local app bundle, Chinese expanded sheet | From a new dirty note with a recovery snapshot, clicked Coding, Back, Forward and the filename field. Typed a new stem without a suffix, chose Coding from Recent Places again, switched away and back, then clicked Save once. The title and session reflected the new Markdown path, all eight bytes matched, and recovery was empty. |
| Repeatable pointer smoke test | The pre-fix control dropped the Cancel click. An isolated Save-first control also failed. The fixed build passed both operations, plus two consecutive Save-first repeats. |

The click tests used accessibility metadata to locate the controls and sent mouse motion, one down and one up at the control center. They did not use AXPress, Return, Go to Folder or the direct-path command to confirm a save. Fixtures were disposable. No system settings were changed.

## Repeat on a Mac

Use an interactive session with a terminal that already has Accessibility access. Choose a writable directory that appears once under Recent Places. With the native sheet expanded, run the following from the repository root and let the test control the pointer until it exits.

```sh
cargo build --locked --bin markion
swift scripts/smoke-macos-save-panel.swift target/debug/markion ~/Coding
```

The script uses a disposable profile, source, filename and focus window. It checks the top-level session entry and both files. The native menu identifiers are specific to the macOS UI and may change in future releases.

## Regression and scope

The locked workspace suite passed 2,722 tests with zero failures and five existing ignored cases. Formatting and strict change validation passed. The local app signature verified and its executable shared the tested terminal build's Mach-O UUID. This fixes the reproduced ordering problem on the tested OS. The macOS service can still consume CPU while hovering after menu selection. Older macOS and Windows were outside this hardware run.
