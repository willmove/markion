//! Markion file classification and the existing termior-derived icon mapping.
use crate::ui::icon::{Icon, icon};
use gpui::{Rgba, Svg};
use markion::{image_extension_supported, is_code_path, is_data_path, is_diagram_path};
use std::path::Path;

/// File-tree icon edge length. Matches termior's `icon_size::SM` (16px) — the
/// size the row layout (root_view.rs) was already designed around.
const FILE_TREE_ICON_SIZE: f32 = 16.0;

/// Coarse file-type classification used to pick a tree icon.
///
/// Mirrors termior's explorer `IconKind`. Kept in lockstep so the two projects
/// classify the same extension the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Folder,
    Rust,
    JavaScript,
    TypeScript,
    Python,
    Go,
    Java,
    Html,
    Css,
    Json,
    Markdown,
    Image,
    Config,
    Code,
    File,
}

/// Maps a path to its [`IconKind`] by name/extension. Direct port of termior's
/// `icon_for`, so the two projects stay in sync if either widens the table.
pub fn icon_for(path: &Path, is_dir: bool) -> IconKind {
    if is_dir {
        return IconKind::Folder;
    }
    let name = path
        .file_name()
        .and_then(|v| v.to_str())
        .unwrap_or_default();
    let ext = path
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if matches!(name, "Cargo.toml" | "package.json" | "pyproject.toml") {
        return IconKind::Config;
    }
    match ext.as_str() {
        "rs" => IconKind::Rust,
        "js" | "jsx" | "mjs" | "cjs" => IconKind::JavaScript,
        "ts" | "tsx" | "mts" | "cts" => IconKind::TypeScript,
        "py" | "pyi" | "pyw" => IconKind::Python,
        "go" => IconKind::Go,
        "java" => IconKind::Java,
        "html" | "htm" | "xhtml" => IconKind::Html,
        "css" | "scss" | "sass" | "less" | "styl" => IconKind::Css,
        "json" | "jsonc" | "json5" | "jsonl" | "ndjson" => IconKind::Json,
        "md" | "markdown" | "mdown" | "mdx" | "qmd" => IconKind::Markdown,
        _ if image_extension_supported(path) => IconKind::Image,
        _ if is_diagram_path(path) => IconKind::Code,
        _ if is_data_path(path) => IconKind::Config,
        _ if is_code_path(path) => IconKind::Code,
        _ => IconKind::File,
    }
}

/// Picks the file-tree glyph + colour for a given [`IconKind`].
///
/// Folders use `folder_color` (the caller passes markion's `palette.active_text`
/// — its closest analogue to termior's accent); files use `file_color`, which
/// the caller has already derived from row state (active / selected / clickable
/// / muted). This function intentionally does NOT apply an additional alpha:
/// double-dimming would make file rows unreadable on muted rows.
pub fn file_tree_icon(kind: IconKind, expanded: bool, file_color: Rgba, folder_color: Rgba) -> Svg {
    let (glyph, tint) = match kind {
        IconKind::Folder if expanded => (Icon::FolderOpen, folder_color),
        IconKind::Folder => (Icon::Folder, folder_color),
        IconKind::Rust
        | IconKind::JavaScript
        | IconKind::TypeScript
        | IconKind::Python
        | IconKind::Go
        | IconKind::Java
        | IconKind::Html
        | IconKind::Css
        | IconKind::Code => (Icon::FileCode, file_color),
        IconKind::Json => (Icon::Braces, file_color),
        // Markdown keeps the "text document" glyph; plain-text files
        // (`.txt`/`.log`/`.csv`/…, which `icon_for` maps to `IconKind::File`)
        // get the plain file outline so the two are visually distinct.
        IconKind::Markdown => (Icon::FileText, file_color),
        IconKind::File => (Icon::File, file_color),
        IconKind::Image => (Icon::FileImage, file_color),
        IconKind::Config => (Icon::FileCog, file_color),
    };
    icon(glyph, FILE_TREE_ICON_SIZE, tint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_for_classifies_extensions_like_termior() {
        assert_eq!(icon_for(Path::new("src/main.rs"), false), IconKind::Rust);
        assert_eq!(icon_for(Path::new("README.md"), false), IconKind::Markdown);
        assert_eq!(icon_for(Path::new("pkg"), true), IconKind::Folder);
        assert_eq!(icon_for(Path::new("Cargo.toml"), false), IconKind::Config);
        assert_eq!(icon_for(Path::new("data.json"), false), IconKind::Json);
        // Data/config text files the file tree lists keep their distinct
        // glyphs: JSON gets its own kind, YAML/TOML share the config kind.
        for extension in markion::DATA_EXTENSIONS {
            let expected = match *extension {
                "json" | "jsonc" | "json5" | "jsonl" | "ndjson" => IconKind::Json,
                _ => IconKind::Config,
            };
            assert_eq!(
                icon_for(Path::new(&format!("file.{extension}")), false),
                expected,
                ".{extension} should map to {expected:?}"
            );
        }
        assert_eq!(icon_for(Path::new("Dockerfile"), false), IconKind::Config);
        assert_eq!(icon_for(Path::new(".gitignore"), false), IconKind::Config);
        assert_eq!(icon_for(Path::new("deploy.sh"), false), IconKind::Code);
        assert_eq!(icon_for(Path::new("query.sql"), false), IconKind::Code);
        for extension in markion::IMAGE_EXTENSIONS {
            assert_eq!(
                icon_for(Path::new(&format!("logo.{extension}")), false),
                IconKind::Image
            );
        }
        assert_eq!(icon_for(Path::new("unknown.xyz"), false), IconKind::File);
    }
}
