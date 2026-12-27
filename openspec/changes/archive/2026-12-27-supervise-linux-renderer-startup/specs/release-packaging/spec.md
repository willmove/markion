## ADDED Requirements

### Requirement: Automatic Linux graphics startup

Markion SHALL select a working display and renderer without requiring user configuration on Linux when a supported combination exists. It SHALL prefer usable native adapters by default, respect explicit overrides and require first-frame submission before recording success.

#### Scenario: Broken preferred display
- **WHEN** Wayland is advertised but cannot connect and X11 is available
- **THEN** Markion attempts X11 automatically without changing the desktop session environment

#### Scenario: Hardware or virtual adapter fails
- **WHEN** default initialization fails on a supported desktop
- **THEN** Markion attempts available alternatives including OpenGL and software rendering within a finite plan
- **AND** it honors the software Vulkan override and preserves the original document arguments

#### Scenario: CPU rendering on a virtual desktop
- **WHEN** equally ranked Linux CPU adapters are available for OpenGL and Vulkan
- **THEN** automatic selection tries software OpenGL first and retains software Vulkan as a fallback
- **AND** the package test checks for non-blank document content on Ubuntu 22.04

#### Scenario: Transient or persistent presentation failure
- **WHEN** a surface needs reconfiguration or repeated frame errors occur
- **THEN** transient errors can redraw and persistent failures before presentation allow another candidate
- **AND** device recovery can retain a software backend on a software-only machine

### Requirement: Supervised Linux launch and diagnostics

Linux launches SHALL isolate graphics initialization crashes and hangs, bound each graphics attempt, and stop startup recovery after a successful presentation. They SHALL report failed attempts and support diagnostics without requiring a rendered window.

#### Scenario: Driver terminates or stalls the process
- **WHEN** a graphics attempt crashes or times out before presentation
- **THEN** the supervisor reaps that process before trying another eligible candidate
- **AND** exhaustion reports one final failure and returns nonzero

#### Scenario: An existing session or unrelated failure
- **WHEN** an invocation forwards to another window, is cancelled, fails outside graphics startup or already presented a frame
- **THEN** the launcher does not retry it or replay document requests

#### Scenario: Compatible or changed environment
- **WHEN** a subsequent automatic launch matches a recent successful configuration
- **THEN** that candidate can run first and its failure still permits alternatives
- **AND** changed drivers, stale or invalid cache data and explicit overrides do not force that cached candidate

#### Scenario: Linux verification
- **WHEN** Linux release checks run on x86_64 or ARM64
- **THEN** they exercise automatic recovery and presentation alongside existing package and software driver checks

## MODIFIED Requirements

### Requirement: Hardware Vulkan SHALL stay preferred over the bundled software driver
The AppImage SHALL prefer system adapters on a new configuration and try the bundled software Vulkan renderer at most once after system rendering fails. It MAY reuse a recent successful software configuration in the same environment. Users SHALL be able to force the bundled stack or disable the fallback through a documented environment variable.

#### Scenario: Working GPU driver keeps hardware rendering
- **WHEN** the AppImage starts with a usable system Vulkan or OpenGL adapter on a new configuration
- **THEN** Markion renders through the system graphics stack

#### Scenario: User forces or disables the software fallback
- **WHEN** the AppImage is launched with `MARKION_SOFTWARE_VULKAN=1`
- **THEN** Markion uses the bundled software stack on the first attempt
- **AND** when launched with `MARKION_SOFTWARE_VULKAN=0`, it never retries with another renderer

#### Scenario: Fallback failure is reported, not retried forever
- **WHEN** renderer initialization also fails on the bundled software stack after system options are exhausted
- **THEN** Markion reports the renderer failure with remediation guidance and exits with a non-zero status without restarting again
