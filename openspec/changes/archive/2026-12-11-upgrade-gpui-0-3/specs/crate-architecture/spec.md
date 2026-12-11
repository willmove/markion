## ADDED Requirements

### Requirement: Standalone GPUI desktop dependency
The root application SHALL resolve GPUI and its desktop platform crates from the same stable release of the standalone GPUI project. Any local compatibility patches SHALL identify their upstream baseline and the Markion behavior they preserve. Workspace member crates SHALL remain GPUI-free.

#### Scenario: Resolve the locked desktop dependency graph
- **WHEN** the repository is built from its committed Cargo lockfile
- **THEN** the GPUI core and each selected desktop backend resolve to the same standalone release
- **AND** local patches can be traced to that release
