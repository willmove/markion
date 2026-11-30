## 1. Desktop integration

- [x] 1.1 Align the Linux window ID and launcher metadata, and verify the desktop entry and icon in the extracted Linux package payloads.

## 2. Emphasis rendering

- [x] 2.1 Update Linux shaping to accept upright fallback faces for slanted text and keep the shaped weight and slant in the glyph cache keys. Run the Linux font-style checks.
- [x] 2.2 Add a regression for the bundled HTML example with Latin and Chinese fonts. Verify glyph coverage, slanted rasterization, and byte indices on Ubuntu.

## Verification

- DEB, RPM, and AppImage packaging smoke checks confirmed the desktop entry and the matching PNG in the extracted payloads.
- The Linux font tests passed on Ubuntu 24.04 and 26.04 under WSL2. In both userspaces, Xvfb showed the expected window class and Weston received the matching Wayland app ID and a window buffer.
- Xvfb captures in Read, Split Preview, and Visual Edit showed the Chinese emphasis and adjacent formatting. The full Ubuntu GNOME Dock was outside the graphical test environment.
