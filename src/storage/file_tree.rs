//! Workspace file-tree scanning and entry create/rename/move/delete.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::image_extension_supported;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileTreeEntryKind {
    Directory,
    File,
}

/// The Markdown file extensions the editor recognises, shared by the file
/// tree's scan filter and the OS drag-and-drop open path so the two never
/// drift apart. Case-insensitive (compared on the ASCII-lowercased form to
/// match Windows's case-insensitive filesystem).
pub const MARKDOWN_EXTENSIONS: &[&str] = &["md", "markdown", "mdown", "mdx", "qmd"];

/// Returns `true` when `path` has a Markdown extension (`md` / `markdown` /
/// `mdown` / `mdx` / `qmd`), compared case-insensitively. Used both by the file-tree scan
/// (below) and by the external drag-and-drop open handler in `main.rs`, so the
/// "what counts as a Markdown file" rule is defined in one place.
pub fn is_markdown_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            MARKDOWN_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
        })
}

/// Subset of [`TEXT_EXTENSIONS`] that represent structured markup, delimited
/// data, or logs rather than Markdown-compatible prose. They remain listed
/// under `FileTreeFileKind::Text` in the file tree, but route to
/// [`DocumentKind::Data`] so they bypass `pulldown-cmark` misrendering and
/// receive bundled whole-file highlighting (CSV, Org Mode, reStructuredText,
/// AsciiDoc) in the code font.
const STRUCTURED_TEXT_EXTENSIONS: &[&str] =
    &["log", "csv", "tsv", "org", "rst", "adoc", "asciidoc"];

fn is_structured_text_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            STRUCTURED_TEXT_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
        })
}

/// The curated plain-text file extensions the file tree lists alongside
/// Markdown. These are textual formats a user would reasonably want to open
/// and edit in a writing-focused editor: notes, logs, lightweight markup, and
/// delimited data. Like `MARKDOWN_EXTENSIONS`, comparison is case-insensitive
/// (ASCII-lowercased). Non-text files (binaries, images, source code, …) are
/// intentionally excluded so the tree stays low-noise.
pub const TEXT_EXTENSIONS: &[&str] = &[
    "txt", "text", "log", "csv", "tsv", "org", "rst", "adoc", "asciidoc",
];

/// Returns `true` when `path` has one of the curated plain-text extensions
/// (`txt`/`text`/`log`/`csv`/…), compared case-insensitively. This governs
/// which non-Markdown files appear in the file tree. It is intentionally
/// separate from `is_markdown_path` (which is still the gate for marking a
/// file as Markdown).
pub fn is_text_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| TEXT_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()))
}

/// The curated data/config file extensions the file tree lists alongside
/// Markdown and plain text. These are structured data, configuration, build,
/// and patch formats opened as data-text documents: they are edited on the
/// source surface only and are never parsed as Markdown. Comparison is
/// case-insensitive (ASCII-lowercased), matching the other extension lists.
pub const DATA_EXTENSIONS: &[&str] = &[
    // Core structured data
    "json",
    "jsonc",
    "json5",
    "jsonl",
    "ndjson",
    "yaml",
    "yml",
    "toml",
    "xml",
    "xsd",
    "xsl",
    "xslt",
    "plist",
    "csproj",
    "fsproj",
    "vbproj",
    "props",
    "targets",
    // Configuration & environment
    "ini",
    "cfg",
    "conf",
    "config",
    "properties",
    "env",
    "editorconfig",
    "nginx",
    "service",
    "socket",
    "timer",
    "desktop",
    "reg",
    // Infrastructure, build, and diffs
    "tf",
    "tfvars",
    "hcl",
    "nix",
    "cmake",
    "mk",
    "mak",
    "dockerfile",
    "diff",
    "patch",
    // Academic writing & graph source formats (covered by bundled two-face grammars)
    "tex",
    "latex",
    "bib",
    "typ",
    "dot",
    "gv",
];

/// Exact filenames (case-insensitive for uppercase project meta files, exact
/// lowercase for dotfiles) recognized as configuration/project-meta data
/// documents even when they have no file extension (or start with `.`, where
/// `Path::extension` returns `None`).
pub const DATA_FILENAMES: &[&str] = &[
    // Dotfiles (hidden unless show_hidden_files is enabled in the file tree,
    // but always directly openable via File → Open / drop / CLI).
    ".env",
    ".gitignore",
    ".gitattributes",
    ".gitmodules",
    ".gitconfig",
    ".dockerignore",
    ".npmignore",
    ".prettierignore",
    ".eslintignore",
    ".editorconfig",
    ".npmrc",
    ".yarnrc",
    ".nvmrc",
    ".prettierrc",
    ".eslintrc",
    ".babelrc",
    ".browserslistrc",
    ".htaccess",
    ".bashrc",
    ".zshrc",
    ".profile",
    ".bash_profile",
    ".zprofile",
    ".vimrc",
    ".tmux.conf",
    // Extensionless build, DevOps, lock, and repository meta files.
    "dockerfile",
    "containerfile",
    "makefile",
    "gnumakefile",
    "bsdmakefile",
    "justfile",
    "procfile",
    "vagrantfile",
    "gemfile",
    "rakefile",
    "brewfile",
    "jenkinsfile",
    "caddyfile",
    "tiltfile",
    "earthfile",
    "pipfile",
    "podfile",
    "fastfile",
    "appfile",
    "build",
    "workspace",
    "cargo.lock",
    "flake.lock",
    "license",
    "licence",
    "notice",
    "authors",
    "contributors",
    "codeowners",
    "copying",
    "changelog",
    "install",
    "readme",
];

/// Returns `true` when `path` is a curated data/config or project-meta file
/// (matched case-insensitively by extension, exact filename, or well-known
/// filename prefixes such as `.env.*`, `Dockerfile.*`, `Containerfile.*`, and
/// `Makefile.*`).
pub fn is_data_path(path: &Path) -> bool {
    if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
        let lower = name.to_ascii_lowercase();
        if DATA_FILENAMES.contains(&lower.as_str()) {
            return true;
        }
        if lower.starts_with(".env.")
            || lower.starts_with("dockerfile.")
            || lower.starts_with("containerfile.")
            || lower.starts_with("makefile.")
        {
            return true;
        }
    }
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| DATA_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()))
}

/// The curated source-code file extensions (Web, scripting, SQL, and
/// programming languages covered by the already-bundled `two-face` / `syntect`
/// syntax set). Always openable through direct open gates (`File → Open`,
/// drag-and-drop, CLI, session restore, recent files, Git conflict view);
/// listed in the file tree when `show_code_files` is enabled so writing-first
/// workspaces stay low-noise by default.
pub const CODE_EXTENSIONS: &[&str] = &[
    // Web & templates
    "html",
    "htm",
    "xhtml",
    "css",
    "scss",
    "sass",
    "less",
    "styl",
    "js",
    "mjs",
    "cjs",
    "jsx",
    "ts",
    "mts",
    "cts",
    "tsx",
    "vue",
    "svelte",
    "astro",
    "graphql",
    "gql",
    "jinja",
    "jinja2",
    "j2",
    "hbs",
    "handlebars",
    "ejs",
    "twig",
    "erb",
    // Shell, scripting, and query languages
    "sh",
    "bash",
    "zsh",
    "fish",
    "ksh",
    "csh",
    "tcsh",
    "ps1",
    "psm1",
    "psd1",
    "bat",
    "cmd",
    "awk",
    "sed",
    "jq",
    "sql",
    "psql",
    // Mainstream programming languages
    "py",
    "pyi",
    "pyw",
    "rs",
    "go",
    "mod",
    "sum",
    "java",
    "kt",
    "kts",
    "scala",
    "sc",
    "groovy",
    "gradle",
    "c",
    "h",
    "cpp",
    "cc",
    "cxx",
    "c++",
    "hpp",
    "hh",
    "hxx",
    "h++",
    "inl",
    "m",
    "mm",
    "cs",
    "csx",
    "fs",
    "fsi",
    "fsx",
    "vb",
    "swift",
    "rb",
    "gemspec",
    "rake",
    "php",
    "phtml",
    "lua",
    "dart",
    "r",
    // Additional languages covered by the bundled two-face syntax set
    "pl",
    "pm",
    "ex",
    "exs",
    "erl",
    "hrl",
    "hs",
    "lhs",
    "ml",
    "mli",
    "clj",
    "cljs",
    "cljc",
    "edn",
    "lisp",
    "el",
    "scm",
    "rkt",
    "zig",
    "nim",
    "cr",
    "jl",
    "d",
    "pas",
    "ada",
    "adb",
    "ads",
    "f",
    "f90",
    "f95",
    "for",
    "proto",
    "thrift",
    "avsc",
    "sol",
    "vy",
    "vim",
    "glsl",
    "vert",
    "frag",
    "comp",
    "hlsl",
    "wgsl",
    "v",
    "sv",
    "vhd",
    "vhdl",
    "asm",
    "s",
    "nasm",
    "ll",
    "wat",
    "wast",
    "tcl",
    "gd",
    "qml",
    "rego",
    "robot",
    "sls",
    "pp",
    "nsi",
    "nsh",
    "cabal",
    "idr",
    "lean",
    "purs",
    "odin",
    "sml",
    "coffee",
    "applescript",
];

/// Standalone Mermaid diagram file extensions. Listed in the writing-focused
/// file tree by default and opened as [`DocumentKind::Diagram`] with source
/// editing alongside live Split Preview / Read diagram rendering.
pub const DIAGRAM_EXTENSIONS: &[&str] = &["mmd", "mermaid"];

/// Returns `true` when `path` has a standalone Mermaid diagram extension
/// (`mmd` / `mermaid`), compared case-insensitively.
pub fn is_diagram_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            DIAGRAM_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
        })
}

/// Returns `true` when `path` has a curated source-code extension (matched
/// case-insensitively) and is not already classified as Markdown, text,
/// data/config, or diagram.
pub fn is_code_path(path: &Path) -> bool {
    if is_markdown_path(path) || is_text_path(path) || is_data_path(path) || is_diagram_path(path) {
        return false;
    }
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| CODE_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str()))
}

/// Which editing surface and derivation pipeline a document gets. Markdown
/// and `.txt`/`.text` prose share the `Markdown` kind (full preview, outline,
/// stats, Visual Edit); structured data/config/academic/tabular files (`Data`)
/// and source code (`Code`) use the source-only highlighted pipeline;
/// standalone Mermaid files (`Diagram`) use source editing with live diagram
/// preview in Split and Read modes. Derived from the file path, so untitled or
/// unknown documents default to `Markdown`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentKind {
    /// Parsed through the Markdown pipeline (preview, outline, stats, Visual
    /// Edit). Covers Markdown files and `.txt`/`.text` prose.
    Markdown,
    /// Structured data, configuration, academic markup, logs/CSV, and
    /// project-meta text: never parsed as Markdown, edited on the source
    /// surface only, highlighted by path.
    Data,
    /// Web, scripting, and programming source code: never parsed as Markdown,
    /// edited on the source surface only, highlighted by path.
    Code,
    /// Standalone Mermaid diagram file (`.mmd` / `.mermaid`): source editing in
    /// the code font paired with live rendered SVG diagram preview in Split and
    /// Read modes (no `pulldown-cmark` parse or Markdown outline).
    Diagram,
}

impl DocumentKind {
    /// Returns `true` when this document runs the Markdown pipeline.
    pub const fn is_markdown(self) -> bool {
        matches!(self, Self::Markdown)
    }

    /// Returns `true` when this document bypasses Markdown derivation and
    /// clamps all view modes to the source editing surface.
    pub const fn is_source_only(self) -> bool {
        matches!(self, Self::Data | Self::Code)
    }

    /// Returns `true` when this document is a standalone Mermaid diagram.
    pub const fn is_diagram(self) -> bool {
        matches!(self, Self::Diagram)
    }

    /// Returns `true` when this document never runs `pulldown-cmark` derivation
    /// (outline, Markdown stats, Visual Edit block tree).
    pub const fn bypasses_markdown_pipeline(self) -> bool {
        !self.is_markdown()
    }

    /// Returns `true` when the editor surface should render in the code font
    /// slot rather than the prose editor font slot.
    pub const fn uses_code_font(self) -> bool {
        !self.is_markdown()
    }

    /// Returns `true` when the editor should run memoized whole-file grammar
    /// highlighting over the buffer.
    pub const fn uses_whole_file_highlight(self) -> bool {
        !self.is_markdown()
    }
}

/// The document kind a tab should carry for `path`. Diagram paths map to
/// [`DocumentKind::Diagram`]; data/config/academic and structured text paths
/// (`.log`/`.csv`/`.tsv`/`.org`/`.rst`/`.adoc`/`.asciidoc`) map to
/// [`DocumentKind::Data`]; source-code paths map to [`DocumentKind::Code`];
/// Markdown, `.txt`/`.text`, and untitled documents map to
/// [`DocumentKind::Markdown`].
pub fn document_kind_for_path(path: Option<&Path>) -> DocumentKind {
    match path {
        Some(path) if is_diagram_path(path) => DocumentKind::Diagram,
        Some(path) if is_data_path(path) || is_structured_text_path(path) => DocumentKind::Data,
        Some(path) if is_code_path(path) => DocumentKind::Code,
        _ => DocumentKind::Markdown,
    }
}

/// Returns `true` when `path` may be opened as a text document (Markdown,
/// curated plain text, data/config/academic text, standalone Mermaid diagram,
/// or source code), compared case-insensitively. This is the single gate every
/// open path (file-tree click, external drag-and-drop, CLI open intent,
/// session restore, workspace switch, git panel) routes through so the
/// surfaces can never drift apart.
pub fn is_openable_text_path(path: &Path) -> bool {
    is_markdown_path(path)
        || is_text_path(path)
        || is_data_path(path)
        || is_diagram_path(path)
        || is_code_path(path)
}

/// The category of a regular file listed in the tree. Only meaningful when
/// `FileTreeEntry::kind == File`; directory entries carry `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileTreeFileKind {
    Markdown,
    Text,
    Data,
    Diagram,
    Code,
    Image,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileTreeEntry {
    pub path: PathBuf,
    pub name: String,
    pub depth: usize,
    pub kind: FileTreeEntryKind,
    /// `None` for directories; a concrete supported kind for files.
    pub file_kind: Option<FileTreeFileKind>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileTree {
    pub root: PathBuf,
    pub entries: Vec<FileTreeEntry>,
    /// Whether the scan includes hidden entries (dotfile names on every
    /// platform, plus Windows-hidden-attribute entries on Windows). Captured
    /// at scan time so `refresh` (called by create/rename/move/delete) keeps
    /// the same visibility rule without the caller having to pass it back in.
    pub show_hidden: bool,
    /// Whether the scan includes P1 source-code files (`FileTreeFileKind::Code`)
    /// alongside Markdown, curated text, P0 data/config, and supported images.
    /// Defaults to `false` so writing workspaces stay low-noise until opted in.
    pub show_code_files: bool,
}

impl FileTree {
    pub fn scan(root: impl AsRef<Path>) -> io::Result<Self> {
        Self::scan_with_filters(root, false, false)
    }

    /// Scans `root` with an explicit hidden-entry visibility rule (keeping
    /// `show_code_files` at its default `false`).
    pub fn scan_with_options(root: impl AsRef<Path>, show_hidden: bool) -> io::Result<Self> {
        Self::scan_with_filters(root, show_hidden, false)
    }

    /// Scans `root` with explicit hidden-entry and source-code visibility
    /// rules. When `show_hidden` is `false`, hidden files and folders are
    /// omitted; when `show_code_files` is `true`, P1 source-code files are
    /// included alongside Markdown, curated text, P0 config/data, and images.
    pub fn scan_with_filters(
        root: impl AsRef<Path>,
        show_hidden: bool,
        show_code_files: bool,
    ) -> io::Result<Self> {
        let root = root.as_ref().to_path_buf();
        let mut entries = Vec::new();
        collect_file_tree_entries(&root, 0, &mut entries, show_hidden, show_code_files)?;
        Ok(Self {
            root,
            entries,
            show_hidden,
            show_code_files,
        })
    }

    pub fn create_file(&mut self, parent: impl AsRef<Path>, name: &str) -> io::Result<PathBuf> {
        let path = safe_child_path(&self.root, parent.as_ref(), name)?;
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        self.refresh()?;
        Ok(path)
    }

    pub fn create_unique_file(
        &mut self,
        parent: impl AsRef<Path>,
        preferred_name: &str,
    ) -> io::Result<PathBuf> {
        let path = unique_child_path(parent.as_ref(), preferred_name);
        fs::File::create(&path)?;
        self.refresh()?;
        Ok(path)
    }

    pub fn create_directory(
        &mut self,
        parent: impl AsRef<Path>,
        name: &str,
    ) -> io::Result<PathBuf> {
        let path = safe_child_path(&self.root, parent.as_ref(), name)?;
        fs::create_dir(&path)?;
        self.refresh()?;
        Ok(path)
    }

    pub fn create_unique_directory(
        &mut self,
        parent: impl AsRef<Path>,
        preferred_name: &str,
    ) -> io::Result<PathBuf> {
        let path = unique_child_path(parent.as_ref(), preferred_name);
        fs::create_dir(&path)?;
        self.refresh()?;
        Ok(path)
    }

    pub fn rename(&mut self, path: impl AsRef<Path>, new_name: &str) -> io::Result<PathBuf> {
        let path = path.as_ref();
        ensure_existing_path_within_root(&self.root, path)?;
        let new_path = path
            .parent()
            .map(|parent| safe_child_path(&self.root, parent, new_name))
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no parent"))?;
        let new_path = new_path?;
        fs::rename(path, &new_path)?;
        self.refresh()?;
        Ok(new_path)
    }

    pub fn rename_unique(
        &mut self,
        path: impl AsRef<Path>,
        preferred_name: &str,
    ) -> io::Result<PathBuf> {
        let path = path.as_ref();
        let parent = path
            .parent()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no parent"))?;
        let preferred_name = sanitize_file_name(preferred_name);
        if path.file_name().and_then(|name| name.to_str()) == Some(preferred_name.as_str()) {
            return Ok(path.to_path_buf());
        }
        let new_path = unique_child_path(parent, &preferred_name);
        fs::rename(path, &new_path)?;
        self.refresh()?;
        Ok(new_path)
    }

    pub fn move_entry(
        &mut self,
        path: impl AsRef<Path>,
        new_parent: impl AsRef<Path>,
    ) -> io::Result<PathBuf> {
        let path = path.as_ref();
        ensure_existing_path_within_root(&self.root, path)?;
        let dest_parent = new_parent.as_ref();
        ensure_destination_parent_within_root(&self.root, dest_parent)?;

        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;

        let source = path.canonicalize()?;
        let dest_parent_canon = dest_parent.canonicalize()?;
        if dest_parent_canon == source || dest_parent_canon.starts_with(&source) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "cannot move a folder into itself or a descendant",
            ));
        }

        let new_path = dest_parent.join(name);
        if new_path.exists() {
            let existing = new_path.canonicalize().unwrap_or_else(|_| new_path.clone());
            if existing == source {
                return Ok(path.to_path_buf());
            }
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "destination already exists",
            ));
        }

        fs::rename(path, &new_path)?;
        self.refresh()?;
        Ok(new_path)
    }

    /// Copy `source` beside itself. `marker` is the localized copy word
    /// (`copy`, `副本`, …). The destination is `{stem} - {marker}{ext}`, then
    /// `{stem} - {marker} ({n}){ext}` starting at 2. Symlinks are copied as
    /// links and are not followed. On failure the destination this call
    /// created is removed. Does not refresh a [`FileTree`] or touch documents.
    pub fn duplicate_entry(source: impl AsRef<Path>, marker: &str) -> io::Result<PathBuf> {
        let source = source.as_ref();
        fs::symlink_metadata(source)?;
        let parent = source
            .parent()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no parent"))?;
        let marker = if marker.trim().is_empty() {
            "copy".to_string()
        } else {
            sanitize_file_name(marker)
        };
        let destination = duplicate_destination(parent, source, &marker)?;
        if let Err(error) = copy_entry_without_following(source, &destination) {
            let _ = remove_created_entry(&destination);
            return Err(error);
        }
        Ok(destination)
    }

    pub fn delete(&mut self, path: impl AsRef<Path>) -> io::Result<()> {
        let path = path.as_ref();
        ensure_existing_path_within_root(&self.root, path)?;
        if path.is_dir() {
            // `remove_dir_all` (not `remove_dir`): folders shown in the tree
            // may be non-empty (the scan no longer prunes by content) and the
            // user can right-click any directory the tree lists.
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
        self.refresh()
    }

    pub fn refresh(&mut self) -> io::Result<()> {
        self.entries.clear();
        // An empty tree is a valid result for a content-free root.
        collect_file_tree_entries(
            &self.root,
            0,
            &mut self.entries,
            self.show_hidden,
            self.show_code_files,
        )?;
        Ok(())
    }

    pub fn filtered_entries(&self, query: &str) -> Vec<FileTreeEntry> {
        let (entries, _) = self.filtered_entries_limited(query, usize::MAX);
        entries
    }

    /// Returns at most `limit` matching entries plus the total match count.
    /// The panel renders a bounded number of rows per frame, so it should not
    /// pay to clone (or lay out) thousands of entries in large workspaces.
    pub fn filtered_entries_limited(
        &self,
        query: &str,
        limit: usize,
    ) -> (Vec<FileTreeEntry>, usize) {
        let query = query.trim().to_ascii_lowercase();
        let mut matched = 0usize;
        let mut entries = Vec::new();
        for entry in &self.entries {
            let matches = query.is_empty()
                || entry.name.to_ascii_lowercase().contains(&query)
                || entry
                    .path
                    .strip_prefix(&self.root)
                    .ok()
                    .and_then(Path::to_str)
                    .map(|path| path.to_ascii_lowercase().contains(&query))
                    .unwrap_or(false);
            if matches {
                if matched < limit {
                    entries.push(entry.clone());
                }
                matched += 1;
            }
        }
        (entries, matched)
    }
}

fn safe_child_path(root: &Path, parent: &Path, name: &str) -> io::Result<PathBuf> {
    if name.is_empty() || Path::new(name).components().count() != 1 || matches!(name, "." | "..") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "name must be a single file or directory name",
        ));
    }

    let root = root.canonicalize()?;
    let parent = parent.canonicalize()?;
    if !parent.starts_with(&root) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "parent is outside the file tree root",
        ));
    }

    let path = parent.join(name);
    if !path.starts_with(&root) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "path is outside the file tree root",
        ));
    }

    Ok(path)
}

fn ensure_existing_path_within_root(root: &Path, path: &Path) -> io::Result<()> {
    let root = root.canonicalize()?;
    let path = path.canonicalize()?;
    if path == root {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "cannot operate on the file tree root",
        ));
    }
    if !path.starts_with(root) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "path is outside the file tree root",
        ));
    }
    Ok(())
}

/// Destination parent of a move: the workspace root itself, or a directory
/// inside it. Unlike [`ensure_existing_path_within_root`], the root is allowed.
fn ensure_destination_parent_within_root(root: &Path, parent: &Path) -> io::Result<()> {
    let root = root.canonicalize()?;
    let parent = parent.canonicalize()?;
    if parent != root && !parent.starts_with(&root) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "parent is outside the file tree root",
        ));
    }
    if !parent.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "destination is not a directory",
        ));
    }
    Ok(())
}

/// Path of `path` relative to `root`, or `None` when `path` is not under `root`.
pub fn workspace_relative_path(root: &Path, path: &Path) -> Option<PathBuf> {
    path.strip_prefix(root).ok().map(Path::to_path_buf)
}

/// Recursively collects Markdown, curated plain-text, curated data/config,
/// and supported image files, plus the folders that contain them, into
/// `entries`.
///
/// Regular files are classified once by extension: Markdown
/// (`md`/`markdown`/`mdown`), curated plain text (`txt`/`text`/`log`/…),
/// curated data/config text (`json`/`yaml`/`yml`/`toml`), or a
/// supported image. Everything else (`.rs`, other binaries, …) is skipped so the sidebar stays
/// low-noise. Directories are kept as nesting rows whenever they exist on disk
/// — empty folders (and folders containing only non-text files) are **not**
/// pruned, so the tree mirrors real workspace structure. The hard-coded
/// directory blacklist is always excluded by `should_skip_file_tree_path`, and
/// hidden entries (dotfile names, or Windows-hidden-attribute entries) are
/// excluded unless `show_hidden` is `true`.
fn collect_file_tree_entries(
    root: &Path,
    depth: usize,
    entries: &mut Vec<FileTreeEntry>,
    show_hidden: bool,
    show_code_files: bool,
) -> io::Result<()> {
    // Classify each child once. A per-comparison `path.is_dir()` inside the
    // sort used to cost two filesystem round-trips per comparison, which
    // dominated scans of large vaults. Always-excluded noise rules (`.git`,
    // `target`, `node_modules`, `.env/` virtualenvs, …) apply to directories
    // only so regular supported dotfiles such as `.env` follow `show_hidden`.
    let mut children = fs::read_dir(root)?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let path = entry.path();
            let is_dir = dir_entry_is_dir(&entry, &path);
            if should_skip_file_tree_entry(&entry, &path, is_dir, show_hidden) {
                return None;
            }
            Some((is_dir, entry.file_name(), path))
        })
        .collect::<Vec<_>>();
    children.sort_by(|(a_dir, a_name, _), (b_dir, b_name, _)| {
        b_dir.cmp(a_dir).then_with(|| a_name.cmp(b_name))
    });

    for (is_dir, file_name, path) in children {
        let name = file_name.to_string_lossy().to_string();
        if is_dir {
            entries.push(FileTreeEntry {
                path: path.clone(),
                name: name.clone(),
                depth,
                kind: FileTreeEntryKind::Directory,
                file_kind: None,
            });
            collect_file_tree_entries(&path, depth + 1, entries, show_hidden, show_code_files)?;
            continue;
        }

        // Regular file: classify once. Markdown, curated text, P0 config/data,
        // optional P1 source code (when `show_code_files` is enabled), and
        // supported images are collected; everything else is skipped.
        let file_kind = if is_markdown_path(&path) {
            FileTreeFileKind::Markdown
        } else if is_text_path(&path) {
            FileTreeFileKind::Text
        } else if is_data_path(&path) {
            FileTreeFileKind::Data
        } else if is_diagram_path(&path) {
            FileTreeFileKind::Diagram
        } else if show_code_files && is_code_path(&path) {
            FileTreeFileKind::Code
        } else if image_extension_supported(&path) {
            FileTreeFileKind::Image
        } else {
            continue;
        };

        entries.push(FileTreeEntry {
            path: path.clone(),
            name,
            depth,
            kind: FileTreeEntryKind::File,
            file_kind: Some(file_kind),
        });
    }

    Ok(())
}

/// Whether a filesystem change at `path` can alter a tree of `root` scanned
/// with `show_hidden`. A path inside an always-excluded directory, or (with
/// hidden entries off) a dot-named entry or anything inside one, cannot.
/// Name rules only: watch events may name deleted paths, so the Windows
/// hidden attribute is not consulted. Paths outside `root` count as relevant.
pub fn file_tree_watch_path_is_relevant(root: &Path, path: &Path, show_hidden: bool) -> bool {
    let Ok(relative) = path.strip_prefix(root) else {
        return true;
    };
    let components: Vec<_> = relative.components().collect();
    let last_index = components.len().saturating_sub(1);
    !components
        .into_iter()
        .enumerate()
        .any(|(index, component)| {
            let std::path::Component::Normal(name) = component else {
                return false;
            };
            let name_str = name.to_str();
            let is_hidden = !show_hidden && name_str.is_some_and(|name| name.starts_with('.'));
            if is_hidden {
                return true;
            }
            // A regular `.env` file at the leaf obeys `show_hidden`; non-leaf
            // `.env/...` paths (Python virtualenv directories) and all other
            // noise directory names remain always excluded.
            if index == last_index && name_str == Some(".env") {
                return false;
            }
            is_always_excluded(Path::new(name))
        })
}

fn should_skip_file_tree_entry(
    entry: &fs::DirEntry,
    path: &Path,
    is_dir: bool,
    show_hidden: bool,
) -> bool {
    (is_dir && is_always_excluded(path)) || is_hidden_entry(entry, path, show_hidden)
}

/// Whether a directory entry is (or links to) a directory. The entry's file
/// type comes with the directory listing, so only symlinks (and Windows
/// junctions) pay for a target lookup, matching `Path::is_dir`.
fn dir_entry_is_dir(entry: &fs::DirEntry, path: &Path) -> bool {
    match entry.file_type() {
        Ok(file_type) if !file_type.is_symlink() => file_type.is_dir(),
        _ => path.is_dir(),
    }
}

/// Directories that are commonly huge or irrelevant to a Markdown workspace.
/// Skipping them keeps the file-tree scan (and the app startup) fast even when
/// the working directory is a large repository or a home folder. This layer is
/// always applied regardless of the show-hidden preference — these entries are
/// treated as build/dependency noise, not OS-hidden files.
fn is_always_excluded(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    matches!(
        name,
        // Version control
        ".git" | ".hg" | ".svn" | ".bzr"
        // Rust / JS / TS build outputs
        | "target" | "node_modules" | "dist" | "build" | "out"
        | ".next" | ".nuxt" | ".svelte-kit" | ".turbo" | ".parcel-cache"
        | "coverage"
        // Package/dependency caches
        | ".cargo" | ".rustup" | "vendor" | "Pods" | "bower_components"
        // Python virtualenvs & caches
        | "venv" | ".venv" | "env" | ".env" | "__pycache__" | ".mypy_cache"
        | ".pytest_cache" | ".tox" | "site-packages"
        // Go / Java / others
        | ".gradle" | ".mvn" | "bin" | "obj"
        // IDE / editor metadata
        | ".idea" | ".vscode" | ".vs"
    )
}

/// OS-hidden entries: dotfile names on every platform (files **and** folders),
/// plus the Windows hidden file attribute on Windows. Gated by `show_hidden` —
/// when the preference is on, this layer is a no-op so hidden entries pass
/// through (still subject to `is_always_excluded` and the extension filter).
fn is_hidden_entry(entry: &fs::DirEntry, path: &Path, show_hidden: bool) -> bool {
    if show_hidden {
        return false;
    }
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    if name.starts_with('.') {
        return true;
    }
    // Best-effort Windows hidden-attribute check. On `metadata` failure (broken
    // symlink, permission, …) treat the attribute as not-set; the dotfile check
    // above still applies independently. Non-Windows builds pay nothing here.
    // The entry's metadata comes with the directory listing; only symlinks
    // re-query so the target's attributes apply, as `fs::metadata` does.
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        let metadata = match entry.file_type() {
            Ok(file_type) if !file_type.is_symlink() => entry.metadata(),
            _ => fs::metadata(path),
        };
        if let Ok(metadata) = metadata
            && metadata.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0
        {
            return true;
        }
    }
    #[cfg(not(windows))]
    {
        let _ = entry;
    }
    false
}

fn unique_child_path(parent: &Path, preferred_name: &str) -> PathBuf {
    let preferred_name = sanitize_file_name(preferred_name);
    let preferred = Path::new(&preferred_name);
    let stem = preferred
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or("Untitled");
    let extension = preferred
        .extension()
        .and_then(|extension| extension.to_str());

    for index in 0.. {
        let name = if index == 0 {
            preferred_name.clone()
        } else if let Some(extension) = extension {
            format!("{stem} {index}.{extension}")
        } else {
            format!("{stem} {index}")
        };
        let path = parent.join(name);
        if !path.exists() {
            return path;
        }
    }

    unreachable!("unbounded loop returns a free child path")
}

fn duplicate_destination(parent: &Path, source: &Path, marker: &str) -> io::Result<PathBuf> {
    let file_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "path has no file name"))?;
    let parsed = Path::new(file_name);
    let stem = parsed
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or(file_name);
    let extension = parsed.extension().and_then(|extension| extension.to_str());
    for index in 1..10_000 {
        let marked = if index == 1 {
            format!("{stem} - {marker}")
        } else {
            format!("{stem} - {marker} ({index})")
        };
        let name = match extension {
            Some(extension) => format!("{marked}.{extension}"),
            None => marked,
        };
        let path = parent.join(name);
        if !path.exists() {
            return Ok(path);
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "no free duplicate name",
    ))
}

fn copy_entry_without_following(source: &Path, destination: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(source)?;
    if metadata.file_type().is_symlink() {
        let target = fs::read_link(source)?;
        return copy_symlink(&target, destination);
    }
    if metadata.is_dir() {
        fs::create_dir(destination)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_entry_without_following(&entry.path(), &destination.join(entry.file_name()))?;
        }
        Ok(())
    } else if metadata.is_file() {
        fs::copy(source, destination).map(|_| ())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "unsupported file type",
        ))
    }
}

fn copy_symlink(target: &Path, destination: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, destination)
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::{symlink_dir, symlink_file};
        symlink_file(target, destination).or_else(|_| symlink_dir(target, destination))
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (target, destination);
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "symlink copy is unsupported on this platform",
        ))
    }
}

fn remove_created_entry(path: &Path) -> io::Result<()> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if metadata.file_type().is_symlink() || metadata.is_file() {
        fs::remove_file(path)
    } else {
        fs::remove_dir_all(path)
    }
}

fn sanitize_file_name(name: &str) -> String {
    let sanitized = name
        .chars()
        .map(|ch| match ch {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            ch if ch.is_control() => '-',
            ch => ch,
        })
        .collect::<String>()
        .trim()
        .trim_end_matches('.')
        .to_string();

    if sanitized.is_empty() {
        "Untitled".to_string()
    } else {
        sanitized
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Helper: write `name` (relative to `root`) with the given bytes.
    fn write(root: &Path, rel: &str, bytes: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    #[test]
    fn file_tree_watch_path_relevance_follows_exclusion_and_hidden_rules() {
        let root = Path::new("/vault");
        let relevant = |rel: &str, show_hidden| {
            file_tree_watch_path_is_relevant(root, &root.join(rel), show_hidden)
        };
        assert!(relevant("notes/a.md", false));
        assert!(relevant("notes", false));
        assert!(!relevant(".git/index", false));
        assert!(!relevant(".git/index", true), "always excluded");
        assert!(!relevant("app/node_modules/x/readme.md", true));
        assert!(!relevant(".obsidian/workspace.json", false));
        assert!(relevant(".obsidian/workspace.json", true));
        assert!(!relevant("notes/.draft.md", false));
        assert!(relevant("notes/.draft.md", true));
        assert!(
            relevant("notes/v1.2/a.md", false),
            "dots inside names are fine"
        );
        assert!(file_tree_watch_path_is_relevant(
            root,
            Path::new("/elsewhere/.git/x"),
            false
        ));
    }

    #[test]
    fn scan_lists_markdown_and_plain_text_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        // A mix of Markdown, plain-text, data, image, and unsupported files.
        write(root, "intro.md", "# Intro");
        write(root, "notes.markdown", "# Notes");
        write(root, "todo.txt", "- buy milk");
        write(root, "run.csv", "a,b\n1,2");
        write(root, "config.json", "{\"a\": 1}");
        write(root, "strings.yaml", "a: 1");
        write(root, "cargo_style.yml", "a: 1");
        write(root, "settings.toml", "a = 1");
        write(root, "image.png", "png-bytes");
        write(root, "src/main.rs", "fn main() {}");
        write(root, "docs/guide.md", "# Guide");
        write(root, "docs/debug.log", "trace");

        let tree = FileTree::scan(root).unwrap();
        let names: Vec<&str> = tree.entries.iter().map(|e| e.name.as_str()).collect();

        // Markdown files present.
        assert!(names.contains(&"intro.md"));
        assert!(names.contains(&"notes.markdown"));
        assert!(names.contains(&"guide.md"));
        // Curated plain-text files are now also listed.
        assert!(names.contains(&"todo.txt"));
        assert!(names.contains(&"run.csv"));
        assert!(names.contains(&"debug.log"));
        // Curated data/config files are listed and classified as Data.
        assert!(names.contains(&"config.json"));
        assert!(names.contains(&"strings.yaml"));
        assert!(names.contains(&"cargo_style.yml"));
        assert!(names.contains(&"settings.toml"));
        // Supported images appear; unrelated source files remain absent.
        assert!(names.contains(&"image.png"));
        assert!(!names.contains(&"main.rs"));
        // Every collected file is classified.
        for entry in tree
            .entries
            .iter()
            .filter(|e| e.kind == FileTreeEntryKind::File)
        {
            match entry.file_kind {
                Some(FileTreeFileKind::Markdown) => assert!(is_markdown_path(&entry.path)),
                Some(FileTreeFileKind::Text) => assert!(is_text_path(&entry.path)),
                Some(FileTreeFileKind::Data) => assert!(is_data_path(&entry.path)),
                Some(FileTreeFileKind::Diagram) => assert!(is_diagram_path(&entry.path)),
                Some(FileTreeFileKind::Code) => assert!(is_code_path(&entry.path)),
                Some(FileTreeFileKind::Image) => assert!(image_extension_supported(&entry.path)),
                None => panic!("file entry missing file_kind: {:?}", entry.path),
            }
        }
        assert!(
            tree.entries
                .iter()
                .any(|e| e.name == "intro.md" && e.file_kind == Some(FileTreeFileKind::Markdown))
        );
        assert!(
            tree.entries
                .iter()
                .any(|e| e.name == "todo.txt" && e.file_kind == Some(FileTreeFileKind::Text))
        );
        assert!(
            tree.entries
                .iter()
                .any(|e| e.name == "config.json" && e.file_kind == Some(FileTreeFileKind::Data))
        );
        assert!(
            tree.entries
                .iter()
                .any(|e| e.name == "image.png" && e.file_kind == Some(FileTreeFileKind::Image))
        );
    }

    #[test]
    fn scan_keeps_empty_folders() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        write(root, "keep.md", "# Keep");
        // An empty folder now appears (it used to be pruned).
        fs::create_dir(root.join("empty")).unwrap();
        // A folder whose subtree contains only supported images also appears.
        write(root, "assets/logo.png", "png-bytes");
        write(root, "assets/unsupported.avif", "avif-bytes");
        // A folder with a Markdown descendant is kept (unchanged).
        write(root, "docs/guide.md", "# Guide");

        let tree = FileTree::scan(root).unwrap();
        let names: Vec<String> = tree.entries.iter().map(|e| e.name.clone()).collect();

        assert!(names.contains(&"docs".to_string()));
        assert!(names.contains(&"guide.md".to_string()));
        // Empty and asset-only folders are now listed as nesting rows.
        assert!(names.contains(&"empty".to_string()));
        assert!(names.contains(&"assets".to_string()));
        assert!(names.contains(&"logo.png".to_string()));
        assert!(!names.contains(&"unsupported.avif".to_string()));
    }

    #[test]
    fn scan_excludes_blacklisted_and_hidden_directories() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        write(root, "keep.md", "# Keep");
        // Blacklisted build/VCS dirs and hidden dirs stay excluded even when
        // they contain text/markdown content.
        write(root, "target/build.log", "log");
        write(root, ".hidden/secret.md", "# Secret");

        let tree = FileTree::scan(root).unwrap();
        let names: Vec<String> = tree.entries.iter().map(|e| e.name.clone()).collect();

        assert!(!names.contains(&"target".to_string()));
        assert!(!names.contains(&"build.log".to_string()));
        assert!(!names.contains(&".hidden".to_string()));
        assert!(!names.contains(&"secret.md".to_string()));
    }

    #[test]
    fn scan_hides_dotfile_files_unless_show_hidden() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        // A dotfile Markdown file plus a regular Markdown file at the root.
        write(root, ".secret.md", "# Secret");
        write(root, ".preview.png", "png");
        write(root, "keep.md", "# Keep");

        let hidden = FileTree::scan_with_options(root, false).unwrap();
        let names: Vec<&str> = hidden.entries.iter().map(|e| e.name.as_str()).collect();
        assert!(
            !names.contains(&".secret.md"),
            "dotfile file must be hidden by default"
        );
        assert!(names.contains(&"keep.md"));
        assert!(!names.contains(&".preview.png"));

        let shown = FileTree::scan_with_options(root, true).unwrap();
        let names: Vec<&str> = shown.entries.iter().map(|e| e.name.as_str()).collect();
        assert!(
            names.contains(&".secret.md"),
            "dotfile file must appear when show_hidden is on"
        );
        assert!(names.contains(&".preview.png"));
        assert!(
            shown.show_hidden,
            "scanned tree must record the show_hidden flag"
        );
    }

    #[test]
    fn scan_hides_dotfile_folders_and_their_children_unless_show_hidden() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        // A dotfile folder containing a Markdown file. When hidden, the whole
        // subtree is omitted; when revealed, both the folder and the child
        // appear (folders are not content-pruned, so the folder shows once the
        // skip predicate lets it through).
        write(root, ".notes/inside.md", "# Inside");
        write(root, ".notes/inside.webp", "webp");
        write(root, "keep.md", "# Keep");

        let hidden = FileTree::scan_with_options(root, false).unwrap();
        let names: Vec<&str> = hidden.entries.iter().map(|e| e.name.as_str()).collect();
        assert!(!names.contains(&".notes"));
        assert!(!names.contains(&"inside.md"));
        assert!(!names.contains(&"inside.webp"));

        let shown = FileTree::scan_with_options(root, true).unwrap();
        let names: Vec<&str> = shown.entries.iter().map(|e| e.name.as_str()).collect();
        assert!(names.contains(&".notes"));
        assert!(names.contains(&"inside.md"));
        assert!(names.contains(&"inside.webp"));
    }

    #[test]
    fn scan_always_excludes_noise_list_regardless_of_show_hidden() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        // Noise-list directories stay excluded even when hidden entries are
        // revealed. `target` is on the always-excluded list (not OS-hidden).
        write(root, "target/build.log", "log");
        write(root, "target/guide.md", "# Guide");
        write(root, "target/preview.png", "png");
        write(root, "node_modules/pkg/index.md", "# Pkg");
        write(root, "keep.md", "# Keep");

        for show_hidden in [false, true] {
            let tree = FileTree::scan_with_options(root, show_hidden).unwrap();
            let names: Vec<String> = tree.entries.iter().map(|e| e.name.clone()).collect();
            assert!(
                !names.contains(&"target".to_string()),
                "target excluded (show_hidden={show_hidden})"
            );
            assert!(
                !names.contains(&"node_modules".to_string()),
                "node_modules excluded (show_hidden={show_hidden})"
            );
            assert!(
                !names.iter().any(|n| n == "build.log"
                    || n == "guide.md"
                    || n == "preview.png"
                    || n == "index.md"),
                "noise-list children excluded (show_hidden={show_hidden})"
            );
            assert!(names.contains(&"keep.md".to_string()));
        }
    }

    #[test]
    fn scan_keeps_markdown_text_filter_when_show_hidden() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        // Hidden entries still pass through the supported-file filter.
        // An unsupported hidden file (`.DS_Store`) never appears in either
        // state, a `.env/` directory stays excluded as a virtualenv dir, while
        // a regular `.env` file and `.draft.md` appear only when show_hidden
        // is enabled.
        write(root, ".DS_Store", "binary-junk");
        write(root, ".env", "SECRET=1");
        write(root, "sub/.env/pyvenv.cfg", "home = /usr");
        write(root, ".draft.md", "# Draft");
        write(root, "keep.md", "# Keep");

        let hidden = FileTree::scan_with_options(root, false).unwrap();
        let names: Vec<&str> = hidden.entries.iter().map(|e| e.name.as_str()).collect();
        assert!(!names.contains(&".DS_Store"));
        assert!(!names.contains(&".env"));
        assert!(!names.contains(&"pyvenv.cfg"));
        assert!(!names.contains(&".draft.md"));

        let shown = FileTree::scan_with_options(root, true).unwrap();
        let names: Vec<&str> = shown.entries.iter().map(|e| e.name.as_str()).collect();
        assert!(
            !names.contains(&".DS_Store"),
            "hidden unsupported file stays excluded even when show_hidden is on"
        );
        assert!(
            !names.contains(&"pyvenv.cfg"),
            ".env virtualenv directory stays excluded even when show_hidden is on"
        );
        assert!(
            shown
                .entries
                .iter()
                .any(|e| e.name == ".env" && e.file_kind == Some(FileTreeFileKind::Data)),
            "regular .env file appears as Data when show_hidden is on"
        );
        assert!(names.contains(&".draft.md"));
    }

    #[test]
    fn scan_with_filters_toggles_code_files_and_lists_p0_configs() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        write(root, "README.md", "# Project");
        write(root, "Dockerfile", "FROM rust:1.80\n");
        write(root, "config.xml", "<root/>");
        write(root, "src/main.rs", "fn main() {}");
        write(root, "web/app.ts", "export const ok = true;");
        write(root, "bin/program.exe", "mz");

        let docs_only = FileTree::scan_with_filters(root, false, false).unwrap();
        let docs_names: Vec<&str> = docs_only.entries.iter().map(|e| e.name.as_str()).collect();
        assert!(docs_names.contains(&"README.md"));
        assert!(docs_names.contains(&"Dockerfile"));
        assert!(docs_names.contains(&"config.xml"));
        assert!(!docs_names.contains(&"main.rs"));
        assert!(!docs_names.contains(&"app.ts"));
        assert!(!docs_names.contains(&"program.exe"));
        assert!(!docs_only.show_code_files);

        let mut with_code = FileTree::scan_with_filters(root, false, true).unwrap();
        assert!(with_code.show_code_files);
        assert!(
            with_code
                .entries
                .iter()
                .any(|e| e.name == "main.rs" && e.file_kind == Some(FileTreeFileKind::Code))
        );
        assert!(
            with_code
                .entries
                .iter()
                .any(|e| e.name == "app.ts" && e.file_kind == Some(FileTreeFileKind::Code))
        );
        assert!(!with_code.entries.iter().any(|e| e.name == "program.exe"));

        // Refresh preserves `show_code_files`.
        with_code.refresh().unwrap();
        assert!(with_code.entries.iter().any(|e| e.name == "main.rs"));
    }

    #[test]
    fn scan_returns_empty_tree_for_truly_empty_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        // A root with only non-text files lists the folders but no file rows.
        write(root, "sub/b.rs", "fn main() {}");
        let tree = FileTree::scan(root).unwrap();
        let names: Vec<String> = tree.entries.iter().map(|e| e.name.clone()).collect();
        assert!(names.contains(&"sub".to_string()));
        assert_eq!(
            tree.entries
                .iter()
                .filter(|e| e.kind == FileTreeEntryKind::File)
                .count(),
            0
        );

        // A truly empty root (no children at all) yields zero entries.
        let empty_root = tempfile::tempdir().unwrap();
        let empty_tree = FileTree::scan(empty_root.path()).unwrap();
        assert!(empty_tree.entries.is_empty());
    }

    #[test]
    fn delete_removes_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "note.md", "# Note");

        let mut tree = FileTree::scan(root).unwrap();
        let file_path = root.join("note.md");
        assert!(file_path.exists());

        tree.delete(&file_path).unwrap();

        assert!(!file_path.exists());
        // The tree refreshes and no longer lists the deleted file.
        assert!(!tree.entries.iter().any(|e| e.path == file_path));
    }

    #[test]
    fn delete_removes_an_empty_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        // Empty folders now appear in the scanned tree; the delete path must
        // still handle them (and uses `remove_dir_all`, which tolerates empty
        // dirs as well as non-empty ones).
        write(root, "keep.md", "# Keep");
        let empty_dir = root.join("empty");
        fs::create_dir(&empty_dir).unwrap();

        let mut tree = FileTree::scan(root).unwrap();
        // Sanity: the empty folder is listed before deletion.
        assert!(tree.entries.iter().any(|e| e.path == empty_dir));
        tree.delete(&empty_dir).unwrap();

        assert!(!empty_dir.exists());
        assert!(!tree.entries.iter().any(|e| e.path == empty_dir));
    }

    #[test]
    fn delete_recursively_removes_a_non_empty_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        // A folder with a nested Markdown file - the only kind that ever
        // appears in the scanned tree.
        write(root, "docs/guide.md", "# Guide");
        let docs_dir = root.join("docs");

        let mut tree = FileTree::scan(root).unwrap();
        // Sanity: the folder is listed and is non-empty on disk.
        assert!(tree.entries.iter().any(|e| e.path == docs_dir));
        assert!(docs_dir.join("guide.md").exists());

        // Previously this returned Err "directory not empty" because
        // `fs::remove_dir` only removes empty folders.
        tree.delete(&docs_dir).unwrap();

        assert!(!docs_dir.exists());
        // After refresh, neither the folder nor its file are listed.
        assert!(
            !tree
                .entries
                .iter()
                .any(|e| e.path == docs_dir || e.path == docs_dir.join("guide.md"))
        );
    }

    #[test]
    fn delete_refuses_paths_outside_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "keep.md", "# Keep");

        let mut tree = FileTree::scan(root).unwrap();
        // A path outside the workspace root must be rejected by the
        // `ensure_existing_path_within_root` guard, regardless of kind.
        let outside = std::env::temp_dir().join("markion-delete-guard-probe");
        fs::write(&outside, "probe").unwrap();
        let result = tree.delete(&outside);
        let _ = fs::remove_file(&outside);
        assert!(result.is_err());
    }

    /// `is_markdown_path` is the shared gate for both the file-tree scan and
    /// the OS drag-and-drop open path, so its extension rule is checked here in
    /// isolation. The handler in `main.rs` additionally guards directories with
    /// `path.is_file()`, so this test only asserts the extension check.
    #[test]
    fn is_markdown_path_recognises_supported_extensions_case_insensitively() {
        assert!(is_markdown_path(Path::new("note.md")));
        assert!(is_markdown_path(Path::new("notes.markdown")));
        assert!(is_markdown_path(Path::new("old.mdown")));
        // Case-insensitive (Windows filesystems are case-insensitive).
        assert!(is_markdown_path(Path::new("UPPER.MD")));
        assert!(is_markdown_path(Path::new("Mixed.Md")));
        assert!(is_markdown_path(Path::new("WEIRD.MARKDOWN")));
        // Path with directories still resolves by final extension.
        assert!(is_markdown_path(Path::new("docs/sub/guide.md")));

        // Non-Markdown extensions.
        assert!(!is_markdown_path(Path::new("image.png")));
        assert!(!is_markdown_path(Path::new("code.rs")));
        assert!(!is_markdown_path(Path::new("readme.txt")));

        // No extension.
        assert!(!is_markdown_path(Path::new("README")));
        assert!(!is_markdown_path(Path::new("docs/")));

        // A directory path with a `.md`-like name but no extension reports false
        // (its final component is a directory, not a Markdown file by name),
        // and a directory without an extension also reports false.
        assert!(!is_markdown_path(Path::new("docs/subfolder")));
    }

    /// `is_text_path` is the gate that admits curated plain-text files into the
    /// tree (separate from `is_markdown_path`, which still governs drag-and-drop
    /// and the Markdown classification). Checks its extension rule in isolation.
    #[test]
    fn is_text_path_recognises_curated_extensions_case_insensitively() {
        for ext in [
            "txt", "text", "log", "csv", "tsv", "org", "rst", "adoc", "asciidoc",
        ] {
            assert!(
                is_text_path(Path::new(&format!("notes.{ext}"))),
                "{ext} should count"
            );
        }
        // Case-insensitive (Windows filesystems are case-insensitive).
        assert!(is_text_path(Path::new("UPPER.TXT")));
        assert!(is_text_path(Path::new("Mixed.Csv")));
        // Path with directories still resolves by final extension.
        assert!(is_text_path(Path::new("docs/sub/debug.log")));

        // Markdown extensions are NOT text-tree-curated here (they are handled
        // by `is_markdown_path`); is_text_path reports false for them so the
        // two classifications stay disjoint.
        assert!(!is_text_path(Path::new("note.md")));
        assert!(!is_text_path(Path::new("notes.markdown")));

        // Non-text extensions.
        assert!(!is_text_path(Path::new("image.png")));
        assert!(!is_text_path(Path::new("code.rs")));
        assert!(!is_text_path(Path::new("config.toml")));

        // No extension.
        assert!(!is_text_path(Path::new("README")));
        assert!(!is_text_path(Path::new("docs/")));
    }

    /// `is_data_path` is the gate that admits curated data/config files into
    /// the tree and classifies them as data-text documents. Checks its
    /// extension rule in isolation and the disjointness of the three
    /// extension lists (Markdown / plain text / data) that the scan relies on.
    #[test]
    fn is_data_path_recognises_data_extensions_case_insensitively() {
        for ext in ["json", "yaml", "yml", "toml"] {
            assert!(
                is_data_path(Path::new(&format!("config.{ext}"))),
                "{ext} should count"
            );
        }
        // Case-insensitive (Windows filesystems are case-insensitive).
        assert!(is_data_path(Path::new("UPPER.JSON")));
        assert!(is_data_path(Path::new("Mixed.Yaml")));
        // Path with directories still resolves by final extension.
        assert!(is_data_path(Path::new("docs/sub/settings.toml")));

        // The three curated lists stay disjoint: Markdown and plain-text
        // extensions are not data, and data extensions are neither of the
        // other two, so the scan's if/else chain classifies unambiguously.
        assert!(!is_data_path(Path::new("note.md")));
        assert!(!is_data_path(Path::new("notes.markdown")));
        assert!(!is_data_path(Path::new("readme.txt")));
        assert!(!is_data_path(Path::new("run.csv")));
        assert!(!is_text_path(Path::new("config.json")));
        assert!(!is_text_path(Path::new("settings.toml")));
        assert!(!is_markdown_path(Path::new("config.json")));
        assert!(!is_markdown_path(Path::new("strings.yaml")));

        // Non-data extensions.
        assert!(!is_data_path(Path::new("image.png")));
        assert!(!is_data_path(Path::new("code.rs")));
        assert!(!is_data_path(Path::new("style.css")));

        // P0 config extensions, dotfiles, and extensionless project files.
        for path in [
            "config.xml",
            "tsconfig.jsonc",
            "settings.ini",
            "app.properties",
            ".env",
            ".env.local",
            ".gitignore",
            ".editorconfig",
            "Dockerfile",
            "Dockerfile.prod",
            "Makefile",
            "Cargo.lock",
            "LICENSE",
            "main.tf",
            "changes.patch",
        ] {
            assert!(
                is_data_path(Path::new(path)),
                "{path} should count as data/config"
            );
        }

        // Unknown extensionless name or directory path.
        assert!(!is_data_path(Path::new("unknownfile")));
        assert!(!is_data_path(Path::new("docs/")));
    }

    #[test]
    fn is_code_path_recognises_web_script_and_programming_languages() {
        for path in [
            "index.html",
            "styles.css",
            "theme.scss",
            "app.js",
            "component.tsx",
            "App.vue",
            "query.sql",
            "deploy.sh",
            "script.ps1",
            "main.rs",
            "service.go",
            "worker.py",
            "Main.java",
            "engine.cpp",
            "engine.hpp",
            "Program.cs",
            "View.swift",
            "schema.proto",
            "build.zig",
        ] {
            assert!(is_code_path(Path::new(path)), "{path} should count as code");
            assert!(!is_data_path(Path::new(path)));
            assert!(!is_markdown_path(Path::new(path)));
            assert!(!is_text_path(Path::new(path)));
        }

        // Non-code formats stay excluded.
        assert!(!is_code_path(Path::new("note.md")));
        assert!(!is_code_path(Path::new("config.json")));
        assert!(!is_code_path(Path::new("Dockerfile")));
        assert!(!is_code_path(Path::new("image.png")));
        assert!(!is_code_path(Path::new("program.exe")));
    }

    /// `document_kind_for_path` decides which editing pipeline a tab carries:
    /// data/config paths get `Data`, source-code paths get `Code`, and
    /// everything else (Markdown, curated text, untitled tabs) gets `Markdown`.
    #[test]
    fn document_kind_for_path_splits_data_from_markdown_pipeline() {
        for path in [
            "config.json",
            "strings.yaml",
            "cargo.yml",
            "settings.toml",
            "pom.xml",
            ".gitignore",
            ".env.example",
            "Dockerfile",
            "Makefile",
            "run.csv",
            "table.tsv",
            "trace.log",
            "notes.org",
            "guide.rst",
            "manual.adoc",
            "paper.tex",
            "refs.bib",
            "report.typ",
            "graph.dot",
        ] {
            assert_eq!(
                document_kind_for_path(Some(Path::new(path))),
                DocumentKind::Data,
                "{path} should be Data"
            );
            assert!(document_kind_for_path(Some(Path::new(path))).is_source_only());
        }
        // Case-insensitive via is_data_path.
        assert_eq!(
            document_kind_for_path(Some(Path::new("UPPER.JSON"))),
            DocumentKind::Data
        );

        for path in ["flow.mmd", "architecture.mermaid", "DIAGRAM.MMD"] {
            assert_eq!(
                document_kind_for_path(Some(Path::new(path))),
                DocumentKind::Diagram,
                "{path} should be Diagram"
            );
            assert!(document_kind_for_path(Some(Path::new(path))).is_diagram());
            assert!(document_kind_for_path(Some(Path::new(path))).bypasses_markdown_pipeline());
        }

        for path in [
            "code.rs",
            "app.tsx",
            "main.py",
            "style.css",
            "run.sh",
            "q.sql",
        ] {
            assert_eq!(
                document_kind_for_path(Some(Path::new(path))),
                DocumentKind::Code,
                "{path} should be Code"
            );
            assert!(document_kind_for_path(Some(Path::new(path))).is_source_only());
        }

        for path in [
            "note.md",
            "guide.mdx",
            "report.qmd",
            "readme.txt",
            "notes.text",
            "image.png",
            "unknownfile",
        ] {
            assert_eq!(
                document_kind_for_path(Some(Path::new(path))),
                DocumentKind::Markdown,
                "{path} should stay Markdown"
            );
        }
        // Untitled documents default to the Markdown pipeline.
        assert_eq!(document_kind_for_path(None), DocumentKind::Markdown);
    }

    /// `is_openable_text_path` is the single union gate every open path
    /// (tree click, external drop, CLI intent, session restore, workspace
    /// switch, git panel) routes through.
    #[test]
    fn is_openable_text_path_unions_all_three_curated_lists() {
        for path in [
            "note.md",
            "notes.markdown",
            "old.mdown",
            "readme.txt",
            "trace.log",
            "run.csv",
            "config.json",
            "strings.yaml",
            "cargo.yml",
            "settings.toml",
            "config.xml",
            ".gitignore",
            ".env",
            "Dockerfile",
            "Makefile",
            "code.rs",
            "style.css",
            "app.ts",
            "script.py",
            "query.sql",
        ] {
            assert!(
                is_openable_text_path(Path::new(path)),
                "{path} should be openable"
            );
        }
        // Case-insensitive.
        assert!(is_openable_text_path(Path::new("UPPER.MD")));
        assert!(is_openable_text_path(Path::new("Data.JSON")));
        assert!(is_openable_text_path(Path::new("MAIN.RS")));

        // Non-text content is not openable as a document.
        assert!(!is_openable_text_path(Path::new("image.png")));
        assert!(!is_openable_text_path(Path::new("program.exe")));
        assert!(!is_openable_text_path(Path::new("archive.zip")));
        assert!(!is_openable_text_path(Path::new("unknownfile")));
        assert!(!is_openable_text_path(Path::new("docs/")));
    }

    /// Exercises the exact drop-filter predicate the external-drag handler in
    /// `main.rs` applies — `path.is_file() && is_openable_text_path(path)` —
    /// against a real temp directory. This covers the substance of the "mixed
    /// drop opens every openable text kind; directories and unsupported files
    /// are skipped" requirement at the logic level. (Synthesizing a full GPUI
    /// `ExternalPaths` drop event would need a window/render harness the
    /// codebase does not have; the end-to-end path is verified manually per
    /// task 6.1 instead.)
    #[test]
    fn drop_filter_opens_every_openable_text_kind() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();

        // A mix of drop candidates: Markdown, curated text, data files, an
        // image, an unsupported file, and a directory. The OS can hand all of
        // them over in a single drag.
        let md = root.join("a.md");
        let txt = root.join("readme.txt");
        let csv = root.join("data.csv");
        let json = root.join("config.json");
        let yaml = root.join("strings.yaml");
        let toml = root.join("settings.toml");
        let png = root.join("logo.png");
        let bin = root.join("program.exe");
        let folder = root.join("notes");
        for path in [&md, &txt, &csv, &json, &yaml, &toml, &png, &bin] {
            fs::write(path, "bytes").unwrap();
        }
        fs::create_dir(&folder).unwrap();

        let dropped: Vec<PathBuf> = vec![
            md.clone(),
            txt.clone(),
            csv.clone(),
            json.clone(),
            yaml.clone(),
            toml.clone(),
            png,
            bin,
            folder.clone(),
        ];

        // The document-open predicate the handler runs per path (the image
        // import intent is classified separately). Mirrors
        // `classify_external_drop_path`'s document branch exactly so this test
        // fails if the two drift.
        let opened: Vec<PathBuf> = dropped
            .into_iter()
            .filter(|p| p.is_file() && is_openable_text_path(p))
            .collect();

        assert_eq!(opened, vec![md, txt, csv, json, yaml, toml]);
        // The image (imported through a separate intent), the unsupported
        // file, and the directory are all skipped by the document predicate.
        assert!(
            !opened
                .iter()
                .any(|p| p.extension().and_then(|e| e.to_str()) == Some("png"))
        );
        assert!(
            !opened
                .iter()
                .any(|p| p.extension().and_then(|e| e.to_str()) == Some("exe"))
        );
        assert!(!opened.iter().any(|p| p == &folder));
    }

    #[test]
    fn workspace_relative_path_strips_root_prefix() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let nested = root.join("notes").join("daily.md");
        assert_eq!(
            workspace_relative_path(root, &nested),
            Some(PathBuf::from("notes").join("daily.md"))
        );
        assert!(workspace_relative_path(root, Path::new("/not-in-workspace.md")).is_none());
    }

    #[test]
    fn move_entry_moves_file_into_another_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "notes/daily.md", "# Daily");
        fs::create_dir(root.join("archive")).unwrap();

        let mut tree = FileTree::scan(root).unwrap();
        let source = root.join("notes").join("daily.md");
        let moved = tree.move_entry(&source, &root.join("archive")).unwrap();

        assert_eq!(moved, root.join("archive").join("daily.md"));
        assert!(moved.exists());
        assert!(!source.exists());
        assert!(tree.entries.iter().any(|e| e.path == moved));
        assert!(!tree.entries.iter().any(|e| e.path == source));
    }

    #[test]
    fn move_entry_same_parent_is_a_noop() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "notes/daily.md", "# Daily");
        let source = root.join("notes").join("daily.md");

        let mut tree = FileTree::scan(root).unwrap();
        let result = tree.move_entry(&source, &root.join("notes")).unwrap();

        assert_eq!(result, source);
        assert!(source.exists());
    }

    #[test]
    fn move_entry_refuses_name_collision() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "notes/daily.md", "# Notes");
        write(root, "archive/daily.md", "# Archive");

        let mut tree = FileTree::scan(root).unwrap();
        let source = root.join("notes").join("daily.md");
        let err = tree
            .move_entry(&source, &root.join("archive"))
            .expect_err("same-name child must fail");
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert!(source.exists());
        assert_eq!(fs::read_to_string(&source).unwrap(), "# Notes");
    }

    #[test]
    fn move_entry_refuses_folder_into_itself_or_descendant() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "docs/guide.md", "# Guide");
        fs::create_dir(root.join("docs").join("inner")).unwrap();
        let docs = root.join("docs");

        let mut tree = FileTree::scan(root).unwrap();
        assert_eq!(
            tree.move_entry(&docs, &docs).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            tree.move_entry(&docs, &docs.join("inner"))
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        assert!(docs.exists());
    }

    #[test]
    fn move_entry_refuses_paths_outside_root() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "keep.md", "# Keep");
        let mut tree = FileTree::scan(root).unwrap();

        let outside = std::env::temp_dir().join("markion-move-guard-probe.md");
        fs::write(&outside, "probe").unwrap();
        let source_err = tree.move_entry(&outside, root);
        let dest_dir = std::env::temp_dir().join("markion-move-guard-dest");
        let _ = fs::create_dir(&dest_dir);
        let dest_err = tree.move_entry(&root.join("keep.md"), &dest_dir);
        let _ = fs::remove_file(&outside);
        let _ = fs::remove_dir(&dest_dir);

        assert!(source_err.is_err());
        assert!(dest_err.is_err());
        assert!(root.join("keep.md").exists());
    }

    #[test]
    fn duplicate_entry_copies_a_file_beside_itself() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("notes.md");
        fs::write(&source, "# Notes").unwrap();

        let copy = FileTree::duplicate_entry(&source, "copy").unwrap();
        assert_eq!(copy, dir.path().join("notes - copy.md"));
        assert_eq!(fs::read_to_string(&copy).unwrap(), "# Notes");
        assert_eq!(fs::read_to_string(&source).unwrap(), "# Notes");
    }

    #[test]
    fn duplicate_entry_copies_folder_contents_including_unlisted_files() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("docs");
        write(&folder, "guide.md", "# Guide");
        write(&folder, "nested/main.rs", "fn main() {}");

        let copy = FileTree::duplicate_entry(&folder, "副本").unwrap();
        assert_eq!(copy, dir.path().join("docs - 副本"));
        assert_eq!(
            fs::read_to_string(copy.join("guide.md")).unwrap(),
            "# Guide"
        );
        assert_eq!(
            fs::read_to_string(copy.join("nested").join("main.rs")).unwrap(),
            "fn main() {}"
        );
    }

    #[test]
    fn duplicate_entry_picks_the_next_free_numbered_name() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("notes.md");
        fs::write(&source, "one").unwrap();
        fs::write(dir.path().join("notes - copy.md"), "taken").unwrap();

        let copy = FileTree::duplicate_entry(&source, "copy").unwrap();
        assert_eq!(copy, dir.path().join("notes - copy (2).md"));
        assert_eq!(fs::read_to_string(&copy).unwrap(), "one");
        assert_eq!(
            fs::read_to_string(dir.path().join("notes - copy.md")).unwrap(),
            "taken"
        );
    }

    #[cfg(unix)]
    #[test]
    fn duplicate_entry_copies_symlink_without_following() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("notes.md");
        fs::write(&source, "# Notes").unwrap();
        let link = dir.path().join("alias.md");
        std::os::unix::fs::symlink(&source, &link).unwrap();

        let copy = FileTree::duplicate_entry(&link, "copy").unwrap();
        assert!(
            fs::symlink_metadata(&copy)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(fs::read_link(&copy).unwrap(), source);
    }

    #[cfg(unix)]
    #[test]
    fn duplicate_entry_removes_partial_destination_when_copy_fails() {
        use std::os::unix::net::UnixListener;

        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("docs");
        fs::create_dir(&folder).unwrap();
        fs::write(folder.join("guide.md"), "# Guide").unwrap();
        UnixListener::bind(folder.join("sock")).unwrap();

        let error = FileTree::duplicate_entry(&folder, "copy").unwrap_err();
        assert_ne!(error.kind(), io::ErrorKind::NotFound);
        assert!(!dir.path().join("docs - copy").exists());
        assert!(folder.join("guide.md").exists());
    }

    #[test]
    fn issue_105_unique_names_keep_leading_dots_and_real_collisions() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "agenda.md", "VISIBLE ORIGINAL");
        write(root, "archive/keep.md", "original folder child");
        let mut tree = FileTree::scan(root).unwrap();

        let draft = tree.create_unique_file(root, ".draft.md").unwrap();
        assert_eq!(draft, root.join(".draft.md"));
        assert!(!root.join("draft.md").exists());

        let agenda = tree.create_unique_file(root, ".agenda.md").unwrap();
        assert_eq!(agenda, root.join(".agenda.md"));
        assert_eq!(
            fs::read_to_string(root.join("agenda.md")).unwrap(),
            "VISIBLE ORIGINAL"
        );
        let second_agenda = tree.create_unique_file(root, ".agenda.md").unwrap();
        assert_eq!(second_agenda, root.join(".agenda 1.md"));

        let archive = tree.create_unique_directory(root, ".archive").unwrap();
        assert_eq!(archive, root.join(".archive"));
        assert_eq!(
            fs::read_to_string(root.join("archive/keep.md")).unwrap(),
            "original folder child"
        );
        assert!(!root.join("archive 1").exists());
        assert_eq!(
            tree.create_unique_file(root, " trailing. ").unwrap(),
            root.join("trailing")
        );
    }

    #[test]
    fn rename_unique_preserves_unchanged_file_names_and_contents() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let contents = "# Rename audit\ncafé 计划";
        write(root, "notes.md", contents);
        write(root, "Café 计划.md", contents);
        let mut tree = FileTree::scan(root).unwrap();

        for name in ["notes.md", "Café 计划.md"] {
            let source = root.join(name);
            let renamed = tree.rename_unique(&source, name).unwrap();

            assert_eq!(renamed, source);
            assert_eq!(fs::read_to_string(&source).unwrap(), contents);
        }
        assert!(!root.join("notes 1.md").exists());
        assert!(!root.join("Café 计划 1.md").exists());
    }

    #[test]
    fn rename_unique_preserves_an_unchanged_folder_name_and_contents() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        write(root, "Meeting notes/inside.md", "# Inside");
        let source = root.join("Meeting notes");
        let mut tree = FileTree::scan(root).unwrap();

        let renamed = tree.rename_unique(&source, "Meeting notes").unwrap();

        assert_eq!(renamed, source);
        assert!(!root.join("Meeting notes 1").exists());
        assert_eq!(
            fs::read_to_string(source.join("inside.md")).unwrap(),
            "# Inside"
        );
    }
}
