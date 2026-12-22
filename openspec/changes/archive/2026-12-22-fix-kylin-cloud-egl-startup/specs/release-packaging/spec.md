## ADDED Requirements

### Requirement: Standalone Linux startup on software-only X11 desktops
On X11 desktops with a working Mesa software OpenGL renderer and no compatible XCB surface formats, Markion SHALL display the editor without requiring a hardware GPU or a separately packaged Vulkan driver. This applies to standalone Cargo builds and packaged applications, including Mesa 20.0 desktops that crash with a null native display.

#### Scenario: Kylin cloud desktop without a Vulkan device
- **WHEN** a user runs a locally built Markion with a Markdown file on such a desktop
- **THEN** the document is visible, remains legible after resizing, and can be edited, saved and reopened
- **AND** no system driver changes or environment overrides are required

#### Scenario: Native presentation or explicit backend selection
- **WHEN** a native adapter works or the user has excluded OpenGL
- **THEN** Markion skips the X11 EGL retry
- **AND** the existing package fallback policy still applies
