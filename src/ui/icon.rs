//! File-tree icon resources and rendering.
//!
//! Icons are compile-time-embedded SVGs (a Lucide subset, ISC licence — see
//! `assets/icons/ui/LICENSE.lucide`), drawn as a monochrome mask via GPUI's
//! `svg()` element. The colour comes from `text_color`, so icons follow the
//! active theme without needing a separate asset set per theme.
//!
//! Adapted from termior’s icon resources. Path classification lives in the host.

use std::borrow::Cow;

use gpui::{AssetSource, Rgba, SharedString, Svg, prelude::*, px, svg};

/// Declares the icon set: variant name → `assets/icons/ui/<file>.svg`.
///
/// Files are read at compile time; a typo'd filename is a compile error, not a
/// runtime missing-icon.
macro_rules! icon_set {
    ($($variant:ident => $file:literal),+ $(,)?) => {
        /// File-tree icons. Add an icon = one line in [`icon_set!`] + one SVG file.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        // An icon asset is "available" even if no caller renders it yet, so an
        // unused variant (e.g. plain `File`) is not a real liveness signal.
        #[allow(dead_code)]
        pub enum Icon {
            $($variant),+
        }

        impl Icon {
            /// Asset path resolved by [`IconAssets`] for GPUI's `svg().path(..)`.
            pub fn path(self) -> &'static str {
                match self {
                    $(Self::$variant => concat!("icons/ui/", $file, ".svg")),+
                }
            }

            /// Every variant, for test traversal.
            #[allow(dead_code)] // referenced only under cfg(test)
            pub const ALL: &'static [Icon] = &[$(Self::$variant),+];
        }

        const EMBEDDED: &[(&str, &[u8])] = &[
            $((
                concat!("icons/ui/", $file, ".svg"),
                include_bytes!(concat!("../../assets/icons/ui/", $file, ".svg")),
            )),+
        ];
    };
}

icon_set! {
    ChevronRight => "chevron-right",
    ChevronDown => "chevron-down",
    Folder => "folder",
    FolderOpen => "folder-open",
    File => "file",
    FileCode => "file-code",
    FileText => "file-text",
    FileImage => "file-image",
    FileCog => "file-cog",
    Braces => "braces",
    Info => "info",
    Lightbulb => "lightbulb",
    MessageSquareWarning => "message-square-warning",
    TriangleAlert => "triangle-alert",
    OctagonAlert => "octagon-alert",
    Close => "x",
    Search => "search",
    ZoomIn => "zoom-in",
    Minus => "minus",
    Plus => "plus",
    Menu => "menu",
    PanelLeft => "panel-left",
    Immersive => "immersive",
    Settings => "settings",
    Send => "arrow-up",
    Stop => "square",
    Copy => "copy",
    History => "clock",
    Trash => "trash",
    Attach => "paperclip",
    Check => "check",
    Text => "text",
    List => "list",
    ListOrdered => "list-ordered",
    ListTodo => "list-todo",
    Quote => "quote",
    Table => "table",
    Columns => "columns",
    Link => "link",
    Sigma => "sigma",
    Cut => "cut",
    Clipboard => "clipboard",
    CopyPlus => "copy-plus",
    ArrowDown => "arrow-down",
    Download => "download",
    Upload => "upload",
    AlignLeft => "align-left",
    AlignCenter => "align-center",
    AlignRight => "align-right",
}

/// GPUI asset source for embedded icons. Install once on `Application::with_assets`.
pub struct IconAssets;

impl AssetSource for IconAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(EMBEDDED
            .iter()
            .find(|(name, _)| *name == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        Ok(EMBEDDED
            .iter()
            .filter(|(name, _)| name.starts_with(path))
            .map(|(name, _)| SharedString::from(*name))
            .collect())
    }
}

/// Draws `icon` at the given edge length and colour.
pub fn icon(icon: Icon, size: f32, color: Rgba) -> Svg {
    svg()
        .path(icon.path())
        .size(px(size))
        .flex_none()
        .text_color(color)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_resolves_to_embedded_bytes() {
        for &variant in Icon::ALL {
            let bytes = IconAssets
                .load(variant.path())
                .expect("asset lookup succeeds")
                .unwrap_or_else(|| panic!("{variant:?} has no embedded bytes"));
            assert!(
                bytes.starts_with(b"<svg"),
                "{variant:?} does not look like an SVG"
            );
        }
    }

    #[test]
    fn unknown_paths_resolve_to_none() {
        assert!(IconAssets.load("icons/ui/nope.svg").unwrap().is_none());
    }

    #[test]
    fn listing_the_icon_directory_returns_every_icon() {
        let listed = IconAssets.list("icons/ui/").unwrap();
        assert_eq!(listed.len(), Icon::ALL.len());
    }
}
