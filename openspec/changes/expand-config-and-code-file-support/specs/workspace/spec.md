## ADDED Requirements

### Requirement: File tree SHALL list P0 config files by default and gate P1 code files behind a preference
The file tree SHALL display P0 configuration/data files (`FileTreeFileKind::Data`, including XML, INI, properties, dotfiles, and extensionless project files such as `Dockerfile` and `Makefile`) alongside Markdown, curated text, and supported images by default. P1 source-code files (`FileTreeFileKind::Code`) SHALL be omitted by default so writing workspaces remain low-noise, and SHALL be included whenever the persisted `show_code_files` preference is enabled (toggleable from Preferences → General and the Files panel header).

#### Scenario: Config files appear by default while code files follow the opt-in toggle
- **WHEN** a workspace contains `README.md`, `Cargo.toml`, `Dockerfile`, `config.xml`, and `src/main.rs` and `show_code_files` is off
- **THEN** `README.md`, `Cargo.toml`, `Dockerfile`, and `config.xml` appear in the file tree and `main.rs` is omitted
- **WHEN** the user enables `show_code_files`
- **THEN** the tree refreshes and lists `src/main.rs` as `FileTreeFileKind::Code` with a code icon

### Requirement: Always-excluded noise entries SHALL apply to directories only
During workspace scanning, the hard-coded build, VCS, dependency, and virtualenv exclusion list (such as `.git`, `target`, `node_modules`, and `.env`) SHALL skip directories only. Supported regular dotfiles such as `.env` SHALL obey the `show_hidden_files` preference rather than being permanently excluded as virtualenv directories.

#### Scenario: Regular .env file obeys show_hidden while .env directory stays excluded
- **WHEN** a workspace contains a regular file `.env` and a subdirectory `sub/.env/venv.cfg`
- **THEN** with `show_hidden_files` off neither appears
- **AND** with `show_hidden_files` on the regular file `.env` appears as a config file while the `.env` directory remains excluded
