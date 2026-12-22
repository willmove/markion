## ADDED Requirements

### Requirement: Linux packages run on glibc 2.31 desktops
The Linux amd64 DEB and x86_64 AppImage SHALL run on glibc 2.31 without replacing the host C library. Release checks SHALL reject a package that requires newer glibc symbols or ships a replacement glibc.

#### Scenario: Launch on Kylin Desktop V10 SP1 2303
- **WHEN** a user opens a Markdown file with either package in the supported x86_64 Kylin X11 session
- **THEN** a visible editor renders the document and the user can edit and save it with the original Unicode text preserved

#### Scenario: Newer toolchain raises the minimum version
- **WHEN** a packaged executable, library or AppImage runtime requires a glibc version above 2.31
- **THEN** Linux package verification fails before publication

### Requirement: Linux startup on older X11 graphics stacks
On supported X11 desktops the application SHALL prefer usable system graphics. DEB and AppImage launches SHALL recover from an unsupported system renderer through a private software implementation at most once per launch, preserve document arguments and honor explicit software-renderer overrides without changing global graphics settings.

#### Scenario: A system renderer is usable
- **WHEN** a supported system graphics adapter can render the editor
- **THEN** Markion opens the document without forcing the private driver

#### Scenario: Graphics initialization fails
- **WHEN** the default graphics stack cannot initialize and the packaged software implementation is usable
- **THEN** the same launch opens a painted editor with the requested file and records the fallback in diagnostics

#### Scenario: User controls fallback
- **WHEN** the user explicitly forces or disables software Vulkan
- **THEN** the application selects the packaged implementation directly or leaves it disabled respectively
- **AND** failure of the final allowed attempt is reported without a restart loop
