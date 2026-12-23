use std::{
    future::Future,
    path::{Path, PathBuf},
    pin::Pin,
};

use gpui::Window;
use markion::{ExportFormat, Language, Msg, t};
#[cfg(target_os = "windows")]
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawWindowHandle, WindowHandle,
};
use rfd::AsyncFileDialog;

#[cfg(target_os = "macos")]
pub(super) mod direct_path;
#[cfg(target_os = "macos")]
mod sheet_order;

const KNOWN_OUTPUT_EXTENSIONS: &[&str] = &[
    "md", "markdown", "mdown", "html", "htm", "pdf", "tex", "latex", "docx", "png", "jpg", "jpeg",
];

#[cfg(target_os = "windows")]
struct WindowsDialogParent(RawWindowHandle);

#[cfg(target_os = "windows")]
impl HasWindowHandle for WindowsDialogParent {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        // SAFETY: The handle is borrowed from the live GPUI window for the
        // duration of dialog construction. `rfd` copies the raw handle.
        Ok(unsafe { WindowHandle::borrow_raw(self.0) })
    }
}

#[cfg(target_os = "windows")]
impl HasDisplayHandle for WindowsDialogParent {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::windows())
    }
}

#[cfg(target_os = "windows")]
fn set_dialog_parent(dialog: AsyncFileDialog, window: &Window) -> AsyncFileDialog {
    match HasWindowHandle::window_handle(window) {
        Ok(handle) => dialog.set_parent(&WindowsDialogParent(handle.as_raw())),
        Err(_) => dialog,
    }
}

#[cfg(not(target_os = "windows"))]
fn set_dialog_parent(dialog: AsyncFileDialog, window: &Window) -> AsyncFileDialog {
    dialog.set_parent(window)
}

// UKUI's portal appends the first filter suffix even to a complete name.
// Keep the format hint in the title and let SaveTarget normalize the name.
// Stripping a repeated suffix after selection could overwrite a different file.
#[cfg(target_os = "linux")]
fn ukui_save_title(desktop: &str, title: &str, label: &str, extensions: &[&str]) -> Option<String> {
    if extensions.is_empty()
        || !desktop
            .split(':')
            .any(|part| part.eq_ignore_ascii_case("UKUI"))
    {
        return None;
    }
    Some(format!("{title} — {label} (*.{})", extensions.join(" *.")))
}

#[cfg(not(target_os = "macos"))]
fn configure_save_dialog(
    dialog: AsyncFileDialog,
    title: &str,
    label: &str,
    extensions: &[&str],
) -> AsyncFileDialog {
    #[cfg(target_os = "linux")]
    if let Some(title) = ukui_save_title(
        &std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
        title,
        label,
        extensions,
    ) {
        return dialog.set_title(title);
    }

    let dialog = dialog.set_title(title);
    if extensions.is_empty() {
        dialog
    } else {
        dialog.add_filter(label, extensions)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SaveTarget {
    Markdown,
    /// Preserves the user's chosen filename and extension for non-Markdown
    /// text, config, and source-code documents without rewriting to `.md`.
    PreserveSource,
    DocxImportMarkdown,
    Export(ExportFormat),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct SaveTargetProfile {
    pub title: Msg,
    pub filter_label: Msg,
    pub accepted_extensions: &'static [&'static str],
    pub canonical_extension: &'static str,
    pub suggested_suffix: &'static str,
}

impl SaveTarget {
    pub(super) fn for_document_path(path: Option<&Path>) -> Self {
        match path {
            Some(path) => {
                let is_canonical_markdown = path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| {
                        ["md", "markdown", "mdown"]
                            .iter()
                            .any(|canonical| ext.eq_ignore_ascii_case(canonical))
                    });
                if is_canonical_markdown {
                    Self::Markdown
                } else {
                    Self::PreserveSource
                }
            }
            None => Self::Markdown,
        }
    }

    pub(super) const fn profile(self) -> SaveTargetProfile {
        match self {
            Self::Markdown | Self::Export(ExportFormat::Markdown) => SaveTargetProfile {
                title: Msg::ItemSaveAs,
                filter_label: Msg::FileTypeMarkdown,
                accepted_extensions: &["md", "markdown", "mdown"],
                canonical_extension: "md",
                suggested_suffix: "md",
            },
            Self::PreserveSource => SaveTargetProfile {
                title: Msg::ItemSaveAs,
                filter_label: Msg::FileTypeMarkdown,
                accepted_extensions: &[],
                canonical_extension: "",
                suggested_suffix: "",
            },
            Self::DocxImportMarkdown => SaveTargetProfile {
                title: Msg::PromptSaveImportedMarkdown,
                filter_label: Msg::FileTypeMarkdown,
                accepted_extensions: &["md", "markdown", "mdown"],
                canonical_extension: "md",
                suggested_suffix: "md",
            },
            Self::Export(ExportFormat::Html) => SaveTargetProfile {
                title: Msg::ItemExportHtml,
                filter_label: Msg::FileTypeStyledHtml,
                accepted_extensions: &["html", "htm"],
                canonical_extension: "html",
                suggested_suffix: "html",
            },
            Self::Export(ExportFormat::PlainHtml) => SaveTargetProfile {
                title: Msg::ItemExportPlainHtml,
                filter_label: Msg::FileTypePlainHtml,
                accepted_extensions: &["html", "htm"],
                canonical_extension: "html",
                suggested_suffix: "plain.html",
            },
            Self::Export(ExportFormat::Pdf) => SaveTargetProfile {
                title: Msg::ItemExportPdf,
                filter_label: Msg::FileTypePdf,
                accepted_extensions: &["pdf"],
                canonical_extension: "pdf",
                suggested_suffix: "pdf",
            },
            Self::Export(ExportFormat::Latex) => SaveTargetProfile {
                title: Msg::ItemExportLatex,
                filter_label: Msg::FileTypeLatex,
                accepted_extensions: &["tex", "latex"],
                canonical_extension: "tex",
                suggested_suffix: "tex",
            },
            Self::Export(ExportFormat::Docx) => SaveTargetProfile {
                title: Msg::ItemExportDocx,
                filter_label: Msg::FileTypeDocx,
                accepted_extensions: &["docx"],
                canonical_extension: "docx",
                suggested_suffix: "docx",
            },
            Self::Export(ExportFormat::Png) => SaveTargetProfile {
                title: Msg::ItemExportPng,
                filter_label: Msg::FileTypePng,
                accepted_extensions: &["png"],
                canonical_extension: "png",
                suggested_suffix: "png",
            },
            Self::Export(ExportFormat::Jpeg) => SaveTargetProfile {
                title: Msg::ItemExportJpeg,
                filter_label: Msg::FileTypeJpeg,
                accepted_extensions: &["jpg", "jpeg"],
                canonical_extension: "jpg",
                suggested_suffix: "jpg",
            },
        }
    }

    pub(super) fn normalize_path(self, path: impl AsRef<Path>) -> PathBuf {
        let path = path.as_ref();
        if matches!(self, Self::PreserveSource) {
            return path.to_path_buf();
        }
        let profile = self.profile();
        let accepted = path
            .extension()
            .and_then(|extension| extension.to_str())
            .filter(|extension| !extension.is_empty())
            .is_some_and(|extension| {
                profile
                    .accepted_extensions
                    .iter()
                    .any(|accepted| extension.eq_ignore_ascii_case(accepted))
            });

        if accepted && !has_appended_incompatible_extension(path, profile) {
            return path.to_path_buf();
        }

        let mut normalized = if accepted {
            path.with_extension("")
        } else {
            path.to_path_buf()
        };
        normalized.set_extension(profile.canonical_extension);
        normalized
    }

    pub(super) fn suggested_name(self, stem: &str) -> String {
        format!("{stem}.{}", self.profile().suggested_suffix)
    }
}

fn has_appended_incompatible_extension(path: &Path, profile: SaveTargetProfile) -> bool {
    path.file_stem()
        .map(Path::new)
        .and_then(Path::extension)
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            KNOWN_OUTPUT_EXTENSIONS
                .iter()
                .any(|known| extension.eq_ignore_ascii_case(known))
                && !profile
                    .accepted_extensions
                    .iter()
                    .any(|accepted| extension.eq_ignore_ascii_case(accepted))
        })
}

pub(super) fn prompt_for_save_path(
    window: &Window,
    directory: &Path,
    suggested_name: &str,
    language: Language,
    target: SaveTarget,
) -> Pin<Box<dyn Future<Output = Option<PathBuf>> + 'static>> {
    let profile = target.profile();
    // Both direct navigation and cancellation work in the compact sheet.
    let title = if cfg!(target_os = "macos") && profile.title == Msg::ItemSaveAs {
        Msg::MacSaveLocationHint
    } else {
        profile.title
    };
    let selection = native_save_panel(
        window,
        directory,
        suggested_name,
        t(language, title),
        t(language, profile.filter_label),
        profile.accepted_extensions,
    );
    Box::pin(async move { selection.await.map(|path| target.normalize_path(path)) })
}

/// Preserve the original extension and bytes when saving historical content.
pub(super) fn prompt_for_historical_copy(
    window: &Window,
    directory: &Path,
    name: &str,
    language: Language,
) -> Pin<Box<dyn Future<Output = Option<PathBuf>> + 'static>> {
    native_save_panel(
        window,
        directory,
        name,
        markion::i18n::git_t(language, markion::i18n::GitMsg::Copy),
        "",
        &[],
    )
}

/// Native panels may shorten a directory (e.g. /private/tmp to /tmp).
/// Git registers the canonical worktree. Resolve the *parent* before
/// admission since the new file need not exist and an existing final
/// symlink must not redirect an atomic replacement to its referent.
fn selected_save_path(path: PathBuf) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => super::comparable_document_path(parent).join(name),
        _ => path,
    }
}

#[cfg(not(target_os = "macos"))]
fn native_save_panel(
    window: &Window,
    directory: &Path,
    name: &str,
    title: &str,
    filter_label: &str,
    extensions: &[&str],
) -> Pin<Box<dyn Future<Output = Option<PathBuf>> + 'static>> {
    let dialog = set_dialog_parent(AsyncFileDialog::new(), window)
        .set_directory(directory)
        .set_file_name(name);
    let dialog = configure_save_dialog(dialog, title, filter_label, extensions);
    Box::pin(async move {
        dialog
            .save_file()
            .await
            .map(|handle| selected_save_path(handle.path().to_path_buf()))
    })
}

#[cfg(target_os = "macos")]
fn mac_parent(window: &Window) -> Option<objc2::rc::Retained<objc2_app_kit::NSWindow>> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    objc2::MainThreadMarker::new()?;
    let RawWindowHandle::AppKit(handle) = HasWindowHandle::window_handle(window).ok()?.as_raw()
    else {
        return None;
    };
    // SAFETY: the borrowed AppKit handle points to GPUI's live NSView
    // on the main thread. Retain its window before ending the borrow.
    unsafe { handle.ns_view.cast::<objc2_app_kit::NSView>().as_ref() }.window()
}

#[cfg(target_os = "macos")]
fn native_save_panel(
    window: &Window,
    directory: &Path,
    name: &str,
    title: &str,
    _filter_label: &str,
    extensions: &[&str],
) -> Pin<Box<dyn Future<Output = Option<PathBuf>> + 'static>> {
    use block2::RcBlock;
    use objc2::{MainThreadMarker, class, msg_send, rc::Retained};
    use objc2_app_kit::{NSModalResponse, NSModalResponseOK, NSSavePanel};
    use objc2_foundation::{NSArray, NSString, NSURL};
    use std::cell::Cell;

    // rfd 0.17 appends the suggested name to the directory URL and raises
    // the sheet to the display shielding level. Keep AppKit's native sheet
    // and field editor attached to the document window.
    let parent = mac_parent(window);
    let directory = NSURL::from_directory_path(directory);
    let name = NSString::from_str(name);
    let title = NSString::from_str(title);
    let types: Vec<_> = extensions
        .iter()
        .map(|ext| NSString::from_str(ext))
        .collect();
    Box::pin(async move {
        let parent = parent?;
        let _main = MainThreadMarker::new()?;
        // As in GPUI, handle nil when the system panel service is unavailable.
        // SAFETY: +savePanel is called on the main thread and returns an
        // autoreleased NSSavePanel or nil.
        let panel: Option<Retained<NSSavePanel>> =
            unsafe { msg_send![class!(NSSavePanel), savePanel] };
        let panel = panel?;
        panel.setDirectoryURL(directory.as_deref());
        panel.setMessage(Some(&title));
        panel.setCanCreateDirectories(true);
        if !types.is_empty() {
            // Keep the exact aliases accepted by the other native backends.
            #[allow(deprecated)]
            panel.setAllowedFileTypes(Some(&NSArray::from_retained_slice(&types)));
        }
        panel.setNameFieldStringValue(&name);
        panel.setExtensionHidden(false);

        let (send, receive) = tokio::sync::oneshot::channel();
        let send = Cell::new(Some(send));
        let handler = RcBlock::new(move |response: NSModalResponse| {
            if let Some(send) = send.take() {
                let _ = send.send(response);
            }
        });
        let _order = sheet_order::SheetOrder::observe(&panel);
        panel.beginSheetModalForWindow_completionHandler(&parent, &handler);
        drop(handler);
        if receive.await.ok()? != NSModalResponseOK {
            return None;
        }
        panel.URL()?.to_file_path().map(selected_save_path)
    })
}

/// Native open-file picker for the Preferences panel Export tab (pandoc
/// binary, DOCX reference template). `filter` `None` shows all files.
pub(super) fn prompt_for_open_file(
    window: &Window,
    language: Language,
    title: Msg,
    filter: Option<(Msg, &[&str])>,
) -> Pin<Box<dyn Future<Output = Option<PathBuf>> + 'static>> {
    let filter_owned = filter.map(|(msg, exts)| (t(language, msg), exts));
    prompt_for_open_file_titled(window, t(language, title), filter_owned)
}

pub(super) fn prompt_for_open_file_titled(
    window: &Window,
    title: &str,
    filter: Option<(&str, &[&str])>,
) -> Pin<Box<dyn Future<Output = Option<PathBuf>> + 'static>> {
    let mut dialog = set_dialog_parent(AsyncFileDialog::new(), window).set_title(title);
    if let Some((filter_label, extensions)) = filter {
        dialog = dialog.add_filter(filter_label, extensions);
    }
    Box::pin(async move {
        dialog
            .pick_file()
            .await
            .map(|handle| PathBuf::from(handle.path()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use markion::MarkdownDocument;

    #[test]
    fn mac_save_panel_explains_keyboard_navigation_in_every_language() {
        for &language in Language::all() {
            let hint = t(language, Msg::MacSaveLocationHint);
            assert!(
                hint.contains("⇧⌘G") && hint.contains("Esc"),
                "{language:?}: {hint}"
            );
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn ukui_save_panel_identifies_the_format_without_a_suffix_filter() {
        let markdown = SaveTarget::Markdown;
        let hint = |desktop, extensions: &[&str]| {
            ukui_save_title(desktop, "Save As", "Markdown", extensions)
        };
        let exts = markdown.profile().accepted_extensions;
        for desktop in ["UKUI", "Kylin:ukui"] {
            assert_eq!(
                hint(desktop, exts).as_deref(),
                Some("Save As — Markdown (*.md *.markdown *.mdown)")
            );
        }
        for desktop in ["", "GNOME", "KDE", "UKUI-other"] {
            assert_eq!(hint(desktop, exts), None);
        }
        assert_eq!(hint("UKUI", &[]), None);
        for name in ["copy.md", "copy.MARKDOWN", "copy.md.md"] {
            assert_eq!(markdown.normalize_path(name), PathBuf::from(name));
        }
    }

    #[test]
    fn a_new_note_in_an_aliased_directory_uses_the_worktree_gate() {
        use markion_git_sync::{AdmissionError, GitOperationRegistry, RepositoryIdentity};
        let dir = tempfile::tempdir().unwrap();
        let root = dunce::canonicalize(dir.path()).unwrap();
        let nested = root.join("nested");
        std::fs::create_dir(&nested).unwrap();
        let alias = nested.join("..");
        #[cfg(unix)]
        let alias = {
            let link = nested.join("alias");
            std::os::unix::fs::symlink(alias, &link).unwrap();
            link
        };
        let path = selected_save_path(alias.join("新建.md"));
        assert_eq!(path, root.join("新建.md"));
        let id = RepositoryIdentity::new(root.clone(), root.join(".git"), root.join(".git"));
        let registry = GitOperationRegistry::default();
        registry.register(id.clone());
        let guard = registry.begin_exclusive(&id, "sync").unwrap();
        assert_eq!(
            registry.try_write(&path).unwrap_err(),
            AdmissionError::Deferred
        );
        let _claim = guard
            .claim_recovery_paths("recover", vec![path.clone()])
            .unwrap();
        drop(guard);
        assert_eq!(
            registry.try_write(&path).unwrap_err(),
            AdmissionError::ConflictOwned
        );
    }

    #[test]
    fn save_target_profiles_cover_markdown_and_every_export_format() {
        let cases = [
            (
                SaveTarget::Markdown,
                Msg::ItemSaveAs,
                Msg::FileTypeMarkdown,
                &["md", "markdown", "mdown"][..],
                "md",
                "md",
            ),
            (
                SaveTarget::Export(ExportFormat::Html),
                Msg::ItemExportHtml,
                Msg::FileTypeStyledHtml,
                &["html", "htm"][..],
                "html",
                "html",
            ),
            (
                SaveTarget::Export(ExportFormat::PlainHtml),
                Msg::ItemExportPlainHtml,
                Msg::FileTypePlainHtml,
                &["html", "htm"][..],
                "html",
                "plain.html",
            ),
            (
                SaveTarget::Export(ExportFormat::Pdf),
                Msg::ItemExportPdf,
                Msg::FileTypePdf,
                &["pdf"][..],
                "pdf",
                "pdf",
            ),
            (
                SaveTarget::Export(ExportFormat::Latex),
                Msg::ItemExportLatex,
                Msg::FileTypeLatex,
                &["tex", "latex"][..],
                "tex",
                "tex",
            ),
            (
                SaveTarget::Export(ExportFormat::Docx),
                Msg::ItemExportDocx,
                Msg::FileTypeDocx,
                &["docx"][..],
                "docx",
                "docx",
            ),
            (
                SaveTarget::Export(ExportFormat::Png),
                Msg::ItemExportPng,
                Msg::FileTypePng,
                &["png"][..],
                "png",
                "png",
            ),
            (
                SaveTarget::Export(ExportFormat::Jpeg),
                Msg::ItemExportJpeg,
                Msg::FileTypeJpeg,
                &["jpg", "jpeg"][..],
                "jpg",
                "jpg",
            ),
        ];

        for (target, title, filter, extensions, canonical, suffix) in cases {
            let profile = target.profile();
            assert_eq!(profile.title, title);
            assert_eq!(profile.filter_label, filter);
            assert_eq!(profile.accepted_extensions, extensions);
            assert_eq!(profile.canonical_extension, canonical);
            assert_eq!(profile.suggested_suffix, suffix);
        }
    }

    #[test]
    fn path_normalization_preserves_aliases_and_repairs_other_extensions() {
        let markdown = SaveTarget::Markdown;
        assert_eq!(markdown.normalize_path("notes"), PathBuf::from("notes.md"));
        assert_eq!(markdown.normalize_path("notes."), PathBuf::from("notes.md"));
        assert_eq!(
            markdown.normalize_path("notes.txt"),
            PathBuf::from("notes.md")
        );
        assert_eq!(
            markdown.normalize_path("NOTES.MarkDown"),
            PathBuf::from("NOTES.MarkDown")
        );
        assert_eq!(
            markdown.normalize_path("notes.pdf.md"),
            PathBuf::from("notes.md")
        );

        let latex = SaveTarget::Export(ExportFormat::Latex);
        assert_eq!(
            latex.normalize_path("论文 final.LATEX"),
            PathBuf::from("论文 final.LATEX")
        );
        assert_eq!(
            latex.normalize_path("论文 final.docx"),
            PathBuf::from("论文 final.tex")
        );

        let jpeg = SaveTarget::Export(ExportFormat::Jpeg);
        assert_eq!(
            jpeg.normalize_path("snapshot.JPEG"),
            PathBuf::from("snapshot.JPEG")
        );

        let html = SaveTarget::Export(ExportFormat::Html);
        assert_eq!(
            html.normalize_path("report.docx.html"),
            PathBuf::from("report.html")
        );
        assert_eq!(
            html.normalize_path("report.v1.html"),
            PathBuf::from("report.v1.html")
        );
        assert_eq!(
            SaveTarget::Export(ExportFormat::PlainHtml).normalize_path("report.plain.html"),
            PathBuf::from("report.plain.html")
        );

        let preserve = SaveTarget::PreserveSource;
        assert_eq!(
            preserve.normalize_path("backup.toml"),
            PathBuf::from("backup.toml")
        );
        assert_eq!(preserve.normalize_path("copy.rs"), PathBuf::from("copy.rs"));
        assert_eq!(
            preserve.normalize_path("Dockerfile"),
            PathBuf::from("Dockerfile")
        );
        assert_eq!(
            SaveTarget::for_document_path(Some(Path::new("settings.toml"))),
            SaveTarget::PreserveSource
        );
        assert_eq!(
            SaveTarget::for_document_path(Some(Path::new("main.rs"))),
            SaveTarget::PreserveSource
        );
        assert_eq!(
            SaveTarget::for_document_path(Some(Path::new("notes.md"))),
            SaveTarget::Markdown
        );
        assert_eq!(SaveTarget::for_document_path(None), SaveTarget::Markdown);
    }

    #[test]
    fn selected_export_target_remains_authoritative_over_typed_extension() {
        let target = SaveTarget::Export(ExportFormat::Pdf);
        assert_eq!(
            target.normalize_path("report.docx"),
            PathBuf::from("report.pdf")
        );
        assert_eq!(target, SaveTarget::Export(ExportFormat::Pdf));
        assert_eq!(
            SaveTarget::Export(ExportFormat::PlainHtml).suggested_name("report"),
            "report.plain.html"
        );
    }

    #[test]
    fn preparing_save_metadata_does_not_mutate_document_or_versioned_cache() {
        let document = MarkdownDocument::from_text("# Title\n\nBody");
        let version = document.version();
        let line_count = document.line_count();
        let text = document.text().to_owned();
        let dirty = document.is_dirty();

        let target = SaveTarget::Export(ExportFormat::Html);
        let _profile = target.profile();
        let _suggested_name = target.suggested_name("Untitled");

        assert_eq!(document.version(), version);
        assert_eq!(document.line_count(), line_count);
        assert_eq!(document.text(), text);
        assert_eq!(document.is_dirty(), dirty);
        assert!(document.path().is_none());
    }
}
