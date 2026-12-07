# Tasks: expand-config-and-code-file-support

## 1. File classification, directory-only exclusion, and code-file tree preference

- [x] 1.1 Expand `src/storage/file_tree.rs` with P0 config/data extensions and exact/prefix filename rules (`is_data_path`), P1 code extensions (`CODE_EXTENSIONS`, `is_code_path`), `DocumentKind::Code` + helper methods, `FileTreeFileKind::Code`, updated `is_openable_text_path`, directory-only `is_always_excluded` handling, and `FileTree::scan_with_filters(root, show_hidden, show_code_files)`. Re-export new helpers in `src/storage/mod.rs` and `src/lib.rs`.
- [x] 1.2 Add `show_code_files: bool` (default `false`) to `AppPreferences` (`src/model.rs`) and TOML persistence (`src/storage/preferences.rs`) with round-trip and fallback unit tests.
- [x] 1.3 Reject binary payloads containing NUL bytes in `read_document_source` (`src/lib.rs`) with unit tests.

## 2. Path-aware highlighting, scope enrichment, and performance guardrails

- [x] 2.1 Add `highlight_source_document(text, path)` in `src/highlight.rs` with 512 KiB size / 16 KiB line-length guardrails, exact/prefix filename lookup, extension lookup via `LanguageRegistry`/`two-face`, and first-line shebang fallback. Enrich `classify_scopes` for tags, functions, sections, and diff scopes while preserving existing token tests.
- [x] 2.2 Update `DocumentTabState::data_highlight_spans` (`src/app/state.rs`) to pass the document path to `highlight_source_document` and key its memoization cache on `(version, Option<PathBuf>)`.

## 3. Editor surface, Save As preservation, icons, UI toggle, and i18n

- [x] 3.1 Update all `DocumentKind` match sites (`editor_element.rs`, `preview.rs`, `root_view.rs`, `workspace.rs`) to treat `DocumentKind::Data | DocumentKind::Code` uniformly through `is_source_only()` / `uses_code_font()`, and use a non-Markdown placeholder for empty source-only tabs.
- [x] 3.2 Add `SaveTarget::PreserveSource` in `src/app/save_dialog.rs` and route non-Markdown Save As flows in `src/app/documents.rs` to preserve the user's chosen extension.
- [x] 3.3 Extend `src/ui/icon.rs` to classify dotfiles, extensionless configs, and additional code/config extensions without adding new SVG assets.
- [x] 3.4 Wire `show_code_files` into `MarkionApp` (`src/app/mod.rs`, `application.rs`, `appearance.rs`, `workspace.rs`, `root_view.rs`): add Preferences → General toggle and Files-panel header quick toggle, with localized strings across all 8 languages (`src/i18n.rs`, `src/i18n/ko.rs`).

## 4. Verification and real-machine testing

- [x] 4.1 Run `cargo test --workspace` and verify all existing and newly added unit/integration tests pass.
- [x] 4.2 Build release binary, measure Phase 1 binary & asset footprint against baseline, and run real-machine GUI verification on X11 opening P0/P1 files, toggling `show_code_files`, testing `.env`/extensionless highlighting, Save As preservation, and large-file degradation.
- [x] 4.3 Run `openspec validate expand-config-and-code-file-support` and commit Phase 1.
