## Purpose

Covers opening, whole-file path-aware syntax highlighting, format-preserving Save As, large-file highlight degradation, and binary-file safeguards for configuration, project metadata, web, scripting, and programming source files without adding external grammar dependencies.

## ADDED Requirements

### Requirement: Configuration and source code files SHALL open in the source-only pipeline
The editor SHALL classify P0 configuration/project-meta files (`DocumentKind::Data`) and P1 web/script/programming source files (`DocumentKind::Code`) by case-insensitive extension and exact/prefix filename rules. All direct open gates SHALL accept Markdown, curated text, config/data, and code paths through `is_openable_text_path`. Both `Data` and `Code` tabs SHALL skip Markdown derivation, clamp view modes to the source editing surface without mutating the stored Markdown mode, and render in the code font slot.

#### Scenario: Dotfile and extensionless config files open as Data documents
- **WHEN** the user opens `.gitignore`, `.env.example`, `Dockerfile`, or `Makefile`
- **THEN** the file opens as a `DocumentKind::Data` tab in the source-only surface with the code font
- **AND** no Markdown preview, outline, or Visual Edit derivation runs for it

#### Scenario: Source code files open as Code documents
- **WHEN** the user opens a `.rs`, `.ts`, `.py`, `.html`, `.css`, `.sh`, or `.sql` file via File → Open, drag-and-drop, CLI intent, or file tree
- **THEN** the file opens as a `DocumentKind::Code` tab in the source-only surface with the code font
- **AND** switching back to a Markdown tab restores the Markdown tab's prior view mode

### Requirement: Whole-file highlighting SHALL resolve grammars by path and guard large files
Whole-file highlighting for `DocumentKind::Data` and `DocumentKind::Code` documents SHALL resolve syntaxes from the bundled `syntect`/`two-face` registry using filename rules, extension lookup, and first-line shebang fallback. Scopes SHALL map into the theme-controlled `HighlightKind` palette and memoize per `(document version, path)`. Files exceeding 512 KiB or containing a line exceeding 16 KiB SHALL bypass grammar highlighting and render as plain text in the code font.

#### Scenario: Filename-matched and code files produce classified spans
- **WHEN** `Dockerfile`, `.env`, `config.xml`, `main.rs`, or `script.sh` is highlighted
- **THEN** whole-file highlighting produces non-empty classified spans that reconstruct the source text byte-for-byte (including CRLF and multibyte UTF-8)

#### Scenario: Large or minified files degrade safely to plain text
- **WHEN** a source document exceeds 512 KiB or contains a single line longer than 16 KiB
- **THEN** whole-file highlighting returns no spans so the editor renders plain text without stalling the UI thread

#### Scenario: Path change invalidates cached highlight spans
- **WHEN** an open tab is renamed or saved to a different file extension without changing its buffer version
- **THEN** cached highlight spans are recomputed for the new path

### Requirement: Non-Markdown Save As SHALL preserve the source filename and extension
When the user invokes Save As on a named non-Markdown document (`DocumentKind::Data`, `DocumentKind::Code`, or non-Markdown curated text), the save flow SHALL suggest the current filename and preserve the user's chosen filename and extension rather than rewriting the extension to `.md`. Markdown documents and untitled drafts SHALL keep the existing Markdown Save As normalization behavior.

#### Scenario: Save As on a config or code tab preserves its extension
- **WHEN** the user invokes Save As on `settings.toml` or `main.rs` and confirms `backup.toml` or `copy.rs`
- **THEN** the editor saves to `backup.toml` or `copy.rs` without replacing the extension with `.md`

### Requirement: Text document loading SHALL reject binary payloads containing NUL bytes
Loading a document through `read_document_source` SHALL reject files containing NUL (`0x00`) bytes as invalid data in addition to invalid UTF-8, reporting the existing localized open-failure status without corrupting editor state.

#### Scenario: Binary payload with a text extension is rejected safely
- **WHEN** a file named `data.conf` contains NUL bytes and the user attempts to open it
- **THEN** opening fails cleanly with an invalid-data error and no tab is corrupted
