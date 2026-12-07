# Proposal: expand-config-and-code-file-support

## Why

Markion already bundles the full `two-face` / `syntect` extended grammar set (~150+ syntaxes, ~961 KiB) and a whole-file highlighted source-only editing pipeline for `.json`, `.yaml`/`.yml`, and `.toml` (`DocumentKind::Data`), yet rejects almost all other configuration, DevOps, web, script, and programming source files. Meanwhile, non-Markdown `Save As` forcibly rewrites extensions to `.md`, whole-file highlighting only inspects `path.extension()` (so dotfiles like `.gitignore`/`.env` and extensionless files like `Dockerfile`/`Makefile` fail to match), `is_always_excluded` blocks `.env` files as if they were Python virtualenv directories, and large or minified source files lack a highlight-time performance guardrail.

## What Changes

- **P0 — Broad configuration, structured data, and project meta-file support**:
  - Extend data/config recognition (`DocumentKind::Data`, `FileTreeFileKind::Data`) to cover structured data and config extensions (`.xml`, `.xsd`, `.xsl`, `.xslt`, `.plist`, `.csproj`, `.fsproj`, `.vbproj`, `.props`, `.targets`, `.jsonc`, `.json5`, `.jsonl`, `.ndjson`, `.ini`, `.cfg`, `.conf`, `.config`, `.properties`, `.env`, `.editorconfig`, `.nginx`, `.tf`, `.tfvars`, `.hcl`, `.nix`, `.cmake`, `.diff`, `.patch`, `.mk`, `.mak`, `.dockerfile`, `.service`, `.socket`, `.timer`, `.desktop`, `.reg`) as well as dotfiles and extensionless project files (`.env`, `.env.*`, `.gitignore`, `.gitattributes`, `.gitmodules`, `.dockerignore`, `.npmignore`, `.prettierignore`, `.eslintignore`, `.editorconfig`, `.npmrc`, `.yarnrc`, `.nvmrc`, `.prettierrc`, `.eslintrc`, `.babelrc`, `.browserslistrc`, `.htaccess`, `.bashrc`, `.zshrc`, `.profile`, `.bash_profile`, `.zprofile`, `.vimrc`, `.tmux.conf`, `Dockerfile`/`Dockerfile.*`, `Containerfile`/`Containerfile.*`, `Makefile`/`GNUmakefile`/`BSDmakefile`/`Makefile.*`, `Justfile`, `Procfile`, `Vagrantfile`, `Gemfile`, `Rakefile`, `Brewfile`, `Jenkinsfile`, `LICENSE`/`LICENCE`/`NOTICE`/`AUTHORS`/`CONTRIBUTORS`/`CODEOWNERS`/`COPYING`/`CHANGELOG`/`INSTALL`/`README`, `Cargo.lock`, `flake.lock`, `Pipfile`, `Podfile`, `Fastfile`, `Appfile`, `BUILD`, `WORKSPACE`, `Tiltfile`, `Earthfile`, `Caddyfile`).
  - Scope `is_always_excluded` in the file tree scan to directories only so a regular `.env` file follows normal hidden-file visibility rules while `.env/` virtualenv directories remain excluded.
- **P1 — Web, scripting, and mainstream programming language support**:
  - Introduce `DocumentKind::Code` and `FileTreeFileKind::Code` covering Web/frontend (`.html`/`.htm`/`.xhtml`, `.css`/`.scss`/`.sass`/`.less`/`.styl`, `.js`/`.mjs`/`.cjs`/`.jsx`, `.ts`/`.mts`/`.cts`/`.tsx`, `.vue`, `.svelte`, `.astro`, `.graphql`/`.gql`, `.jinja`/`.jinja2`/`.j2`, `.hbs`/`.handlebars`, `.ejs`, `.twig`, `.erb`), shell/scripts/SQL (`.sh`/`.bash`/`.zsh`/`.fish`/`.ksh`/`.csh`/`.tcsh`, `.ps1`/`.psm1`/`.psd1`, `.bat`/`.cmd`, `.awk`, `.sed`, `.jq`, `.sql`/`.psql`), and mainstream + extended programming languages covered by the already-bundled `two-face` syntax set (`.py`, `.rs`, `.go`, `.java`, `.kt`, `.scala`, `.groovy`, `.gradle`, `.c`/`.h`/`.cpp`/`.hpp`/`.cc`/`.cxx`/`.m`/`.mm`, `.cs`, `.fs`, `.vb`, `.swift`, `.rb`, `.php`, `.lua`, `.dart`, `.r`, `.pl`/`.pm`, `.ex`/`.exs`, `.erl`/`.hrl`, `.hs`/`.lhs`, `.ml`/`.mli`, `.clj`/`.cljs`/`.cljc`/`.edn`, `.lisp`/`.el`/`.scm`/`.rkt`, `.zig`, `.nim`, `.cr`, `.jl`, `.d`, `.pas`, `.ada`/`.adb`/`.ads`, `.f`/`.f90`/`.f95`, `.proto`, `.thrift`, `.sol`, `.vy`, `.vim`, `.glsl`/`.vert`/`.frag`/`.comp`/`.hlsl`/`.wgsl`, `.v`/`.sv`, `.vhd`/`.vhdl`, `.asm`/`.s`/`.nasm`, `.ll`, `.wat`/`.wast`, `.tcl`, `.gd`, `.qml`, `.rego`, `.robot`, `.sls`, `.nsi`/`.nsh`, `.cabal`, `.idr`, `.lean`, `.purs`, `.odin`, `.sml`, `.coffee`, `.applescript`, etc.).
  - All open gates (`is_openable_text_path`: File → Open, drag-and-drop, CLI startup open intent, session restore, recent files, Git panel) accept every P0 and P1 format directly.
  - Keep the file tree writing-focused by default (`show_code_files = false`, listing Markdown + curated text + P0 config/data + images) and add a persisted `show_code_files` preference plus a one-click Files-panel header toggle and Preferences → General toggle to include `FileTreeFileKind::Code` entries when browsing repositories.
- **Path-aware whole-file highlighting, scope polish, and guardrails**:
  - Upgrade whole-file highlighting to accept `&Path` (matching exact filenames, filename prefixes like `.env.*`/`Dockerfile.*`, extensions, and first-line shebang fallback via the existing `two-face` registry — zero new grammar crates or dependencies).
  - Enrich `classify_scopes` with function/tag/section/diff scope mappings within existing `HighlightKind` token classes.
  - Add a large-file (> 512 KiB) and long-line (> 16 KiB) highlight bypass guardrail so minified bundles or huge logs never stall the UI thread; key highlight memoization by `(version, path)` so in-place renames/Save As never serve stale spans.
  - Reject binary files containing NUL bytes in `read_document_source`.
  - Add format-preserving `SaveTarget::PreserveSource` so `Save As` on non-Markdown tabs keeps the current filename/extension instead of forcing `.md`.
  - Localize all new UI strings across all 8 supported languages (`src/i18n.rs`, `src/i18n/ko.rs`).

## Capabilities

### New Capabilities

- `source-text-editing`: Covers opening, whole-file path-aware syntax highlighting, format-preserving Save As, large-file highlight degradation, and binary-rejection safeguards for P0 configuration/project-meta files and P1 source-code files using the existing bundled `two-face` grammar set with zero new crate dependencies.

### Modified Capabilities

- `workspace`: File tree scan lists P0 config/data files by default, limits always-excluded directory noise filtering to directories (allowing regular `.env` files when hidden files are shown), and introduces a persisted preference + sidebar toggle (`show_code_files`) for listing P1 code files while keeping direct open gates open for all P0 and P1 formats.

## Impact

- `src/storage/file_tree.rs`, `src/storage/mod.rs`, `src/storage/preferences.rs`, `src/lib.rs`, `src/model.rs`
- `src/highlight.rs`, `crates/markdown/src/highlight.rs`
- `src/app/state.rs`, `src/app/documents.rs`, `src/app/save_dialog.rs`, `src/app/editor_element.rs`, `src/app/preview.rs`, `src/app/root_view.rs`, `src/app/workspace.rs`, `src/app/appearance.rs`, `src/app/application.rs`, `src/app/mod.rs`
- `src/ui/icon.rs`, `src/i18n.rs`, `src/i18n/ko.rs`
- **Invariants preserved**: per-version `Arc` caches and zero Markdown derivation on `Data`/`Code` tabs; memoized whole-file highlighting with large-file/long-line guardrails; bounded file-tree row rendering; GPUI-free member crates; **zero new external dependencies**.

**Non-goals:** Phase 2 formats (reclassifying `TEXT_EXTENSIONS`, `.mdx`/`.tex`/`.typ`/`.mmd` live diagram preview, `.html`/`.odt`/`.epub` rich-document import); embedded LSP/linters/formatters; `tree-sitter` language crates; line-number gutter; PDF reading.
