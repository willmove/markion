## ADDED Requirements

### Requirement: macOS translucency uses behind-window blur, higher tint opacity, and a unified title bar
On macOS in translucent Compact mode, the window backdrop SHALL use `NSVisualEffectMaterial::UnderWindowBackground` with behind-window blending and an elevated theme-tint opacity. The topmost title bar above document tabs SHALL share that backdrop and surface tint while retaining traffic lights, active title, drag, double-click, and fullscreen collapse, reverting to solid theme surfaces when translucency is off or Standard mode is active.

#### Scenario: macOS Compact mode renders a subtle frosted backdrop including the top bar
- **WHEN** Markion runs on macOS in Compact mode with translucency enabled
- **THEN** the topmost title bar above the document tabs, the Compact toolbar/tab row, the side panes, and the status bar share the same blurred backdrop and elevated macOS theme-tint opacity
- **AND** primary document surfaces remain opaque

#### Scenario: macOS title bar keeps native controls and title behavior
- **WHEN** the user views, drags, double-clicks, or enters fullscreen on a macOS window
- **THEN** the topmost title bar displays the active document title alongside native traffic lights, drags and double-clicks the window normally, and collapses cleanly in fullscreen while keeping dropdown menus and overlays aligned

#### Scenario: Disabling translucency or using Standard mode restores solid surfaces
- **WHEN** the user disables Compact translucency or switches to Standard mode on macOS
- **THEN** the topmost title bar and secondary chrome immediately return to opaque theme surfaces
