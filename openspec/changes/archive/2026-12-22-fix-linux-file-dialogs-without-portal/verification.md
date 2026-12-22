# Linux file chooser verification

## Wuying report

The user confirmed that the updated Markion starts on Kylin Desktop V10 23.03 with Mesa 20.0.8, renders Chinese and scales correctly. In the next trace GPUI selected llvmpipe through X11 EGL. Each Open or Open Folder operation then logged a separate D-Bus `ServiceUnknown` for `org.freedesktop.portal.Desktop` during FileChooser and Request setup.

## Comparison

Termior prepares Mesa software rendering when no accessible render node is available. Its patched wgpu-hal can use the default X11 display on an XCB session. Markion already has a verified graphics path for this environment.

For folder selection, Termior's `crates/termior-ui/src/workspace_view/workspace_data.rs` uses `rfd::AsyncFileDialog`. Termior's locked rfd 0.18 and Markion's rfd 0.17.2 both support a Zenity fallback. Markion previously used the GPUI portal-only path for Open and Open Folder. The fix carries the local-dialog behavior into that shared path. It does not change Termior or require a new Rust dependency.

## Local reproduction and checks

The test environment was an isolated Ubuntu 20.04 instance with Xvfb, Openbox and a private D-Bus session. The control binary from the preceding renderer fix reproduced both failed actions. These results are local and separate from the user's confirmation of graphics startup.

| Case | Result |
| --- | --- |
| Mesa 20.0.4 llvmpipe and Mesa 21.2.6, no portal, real Zenity 3.32 | Ctrl+O opened `文档 example.md`. Ctrl+Shift+O selected `资料 2026`. The Files sidebar listed `selected.md` and the session stored the selected root. |
| Cancel file and folder selection with unsaved text | The original file remained active, the workspace stayed unchanged and the unsaved marker was still present on save. |
| Private D-Bus chooser returning selections, cancellation, access denial and unknown method | File and folder URIs opened. Cancellation and denial left the original document in place. Only the unknown method launched Zenity, once. |
| Missing portal and missing helper | Both actions reported a failure in the status bar and left the active file unchanged. |
| Multiple selection in Zenity | Paths containing a vertical bar, spaces and Chinese characters remained separate. |
| Automated chooser check | The control binary failed. The fix passed three consecutive runs and also passed without a reachable session bus. |
| Local package checks | The installed DEB and AppImage in extract-and-run mode both passed the real Zenity checks on Mesa 20.0.4. The minimum-runtime script passed the new chooser check and all nine graphics scenarios. |
| Linux targeted tests | Six app tests covering folder selection and save dialogs and two font tests passed. |
| Windows workspace | `cargo test --workspace --locked --jobs 3` passed with 2,680 successful tests, zero failures and six ignored tests. |
| Static checks | Workspace formatting, formatting of the modified GPUI files, ShellCheck, actionlint and strict OpenSpec change validation passed. |

The local package fixtures used a development executable with debug assertions in the previous test packages. The release verification workflow runs the same automated chooser check on the release executable. No release was published.
