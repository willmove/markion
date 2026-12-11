## 1. Dependencies and Desktop Compatibility

- [x] 1.1 Switch to the standalone GPUI 0.3.0 dependency graph and preserve required native and core patches. Verify the resolved versions and review the patch inventory against the published baseline.
- [x] 1.2 Adapt native startup, window operations, editor elements, and the GPUI test harness to the 0.3 API. Verify startup, external open, rendering, scrolling, input, and dialogs with the available platform checks.

## 2. Accessibility and Documentation

- [x] 2.1 Apply GPUI accessibility roles, localized names, and state to visible view-mode and document-tab controls. Verify the accessibility tree and activation behavior.
- [x] 2.2 Update the READMEs, contributor documentation, and platform troubleshooting. Verify upstream links and document the retained compatibility patches.

## 3. Verification

- [x] 3.1 Run formatting, locked build and workspace tests, and the platform checks available in this environment. Record any platform or assistive-technology checks that still need a native host.
- [x] 3.2 Validate and archive the OpenSpec change after checking the implementation against the capability deltas.

## Verification evidence

- The locked Windows x86_64 build and all nine native edit and clipboard replay cases passed. The workspace suite passed 2,547 tests with five opt-in cases ignored. Windows UI Automation exercised the View menu and document tabs in both Compact and Standard chrome.
- The Linux x86_64 build and the two Linux font tests passed in Ubuntu 24.04 under WSL2. The nine-case native edit and clipboard replay passed on X11 with Vulkan and OpenGL and on Weston with Vulkan. Weston received a keyboard press before the replay checked the system clipboard offer. A separate X11 run verified Lavapipe restart from an AppImage-style directory and forwarded a second Markdown file into the restarted window. The pacman launcher test passed.
- The macOS GPUI platform code passed cross-target checks for Apple Silicon and Intel. Actual Mac window rendering and VoiceOver need a native Mac. Input-method replay exercises application callbacks and composition geometry. The OS candidate picker needs interactive testing on the installed desktop input method.
