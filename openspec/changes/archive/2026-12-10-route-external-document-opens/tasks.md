## 1. Preferences and desktop entry points

- [x] 1.1 Persist and localize the default-on single-instance toggle and default document opens to a new tab.
- [x] 1.2 Wire argument batches, macOS file URLs, and Markdown package metadata to external opens.

## 2. Delivery to running windows

- [x] 2.1 Register live windows and forward external requests with desktop activation.
- [x] 2.2 Reuse existing tab identity and safe replacement when loading incoming documents.

## 3. Verification

- [x] 3.1 Verify preference migration, path forwarding, startup and tab selection with regression coverage.
- [x] 3.2 Validate the change and inspect the desktop packaging metadata.

The macOS bundle was packaged and checked with LaunchServices for cold launch, multiple files, duplicate focus, adjacent launches, and live preference changes. The Linux desktop entry rendered with Markdown MIME handling and the multiple-file argument field. Native Windows and Linux GUI behavior was outside local testing.

The macOS bundle also reused its existing window with no single_instance preference saved. Workspace testing passed 2,541 tests with the pre-existing macOS shortcut reset failure for issue #86 excluded. The failure was reproduced on a baseline test binary.
