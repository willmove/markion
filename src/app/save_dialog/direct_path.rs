//! A local text field remains usable even if the remote file browser stops
//! delivering clicks. No system overwrite confirmation is available here.
use std::{
    cell::Cell,
    fs,
    future::Future,
    io,
    path::{Path, PathBuf},
    pin::Pin,
};

use block2::RcBlock;
use gpui::{BackgroundExecutor, Window};
use markion::{Language, Msg, t};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSModalResponse, NSTextField};
use objc2_foundation::{NSSize, NSString};

use super::{SaveTarget, mac_parent};

fn new_path(input: &str, home: Option<&Path>, target: SaveTarget) -> io::Result<PathBuf> {
    let invalid = || io::Error::from(io::ErrorKind::InvalidInput);
    if input.chars().any(char::is_control) || input.ends_with('/') || input.ends_with("/.") {
        return Err(invalid());
    }
    let path = Path::new(input);
    let path = if let Ok(relative) = path.strip_prefix("~") {
        if relative.as_os_str().is_empty() {
            return Err(invalid());
        }
        home.ok_or_else(invalid)?.join(relative)
    } else {
        path.to_owned()
    };
    if !path.is_absolute() || path.file_name().is_none() || path.is_dir() {
        return Err(invalid());
    }
    let path = target.normalize_path(&path);
    let parent = dunce::canonicalize(path.parent().ok_or_else(invalid)?)?;
    if !parent.is_dir() {
        return Err(invalid());
    }
    let path = parent.join(path.file_name().ok_or_else(invalid)?);
    // This check gives immediate feedback, even for dangling symlinks.
    // save_as_new enforces exclusivity atomically at publication time.
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(path),
        Ok(_) => Err(io::ErrorKind::AlreadyExists.into()),
        Err(e) => Err(e),
    }
}

pub(in crate::app) fn prompt(
    window: &Window,
    suggested: PathBuf,
    language: Language,
    target: SaveTarget,
    executor: BackgroundExecutor,
) -> Pin<Box<dyn Future<Output = Option<PathBuf>> + 'static>> {
    let parent = mac_parent(window);
    Box::pin(async move {
        let parent = parent?;
        let main = MainThreadMarker::new()?;
        let mut value = suggested.to_str()?.to_owned();
        let mut hint = t(language, Msg::MacSavePathHint);
        loop {
            let alert = NSAlert::new(main);
            alert.setMessageText(&NSString::from_str(t(language, Msg::ItemSaveToPath)));
            alert.setInformativeText(&NSString::from_str(hint));
            let field = NSTextField::textFieldWithString(&NSString::from_str(&value), main);
            field.setFrameSize(NSSize::new(460., 24.));
            field.setUsesSingleLineMode(true);
            alert.setAccessoryView(Some(&field));
            let _ =
                alert.addButtonWithTitle(&NSString::from_str(t(language, Msg::DialogButtonSave)));
            let cancel =
                alert.addButtonWithTitle(&NSString::from_str(t(language, Msg::DialogButtonCancel)));
            cancel.setKeyEquivalent(&NSString::from_str("\x1b"));
            alert.window().setInitialFirstResponder(Some(&field));
            let (send, receive) = tokio::sync::oneshot::channel();
            let send = Cell::new(Some(send));
            let handler = RcBlock::new(move |response: NSModalResponse| {
                if let Some(send) = send.take() {
                    let _ = send.send(response);
                }
            });
            alert.beginSheetModalForWindow_completionHandler(&parent, Some(&handler));
            drop(handler);
            if receive.await.ok()? != NSAlertFirstButtonReturn {
                return None;
            }
            value = field.stringValue().to_string();
            let input = value.clone();
            let result = executor
                .spawn(async move { new_path(&input, std::env::home_dir().as_deref(), target) })
                .await;
            match result {
                Ok(path) => return Some(path),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                    use markion::i18n::{GitMsg, git_t};
                    hint = git_t(language, GitMsg::SaveDestinationChanged);
                }
                Err(_) => hint = t(language, Msg::MacSavePathInvalid),
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_paths_use_existing_folders_and_document_extensions() {
        let dir = tempfile::tempdir().unwrap();
        let home = dunce::canonicalize(dir.path()).unwrap();
        let folder = home.join("Coding");
        fs::create_dir(&folder).unwrap();
        let md = |input: &str| new_path(input, Some(&home), SaveTarget::Markdown);
        assert_eq!(
            md("~/Coding/测试 笔记").unwrap(),
            folder.join("测试 笔记.md")
        );
        let alias = folder.join("Copy.MDOWN");
        assert_eq!(md(alias.to_str().unwrap()).unwrap(), alias);
        assert_eq!(
            new_path(
                "~/Coding/data.json",
                Some(&home),
                SaveTarget::PreserveSource
            )
            .unwrap(),
            folder.join("data.json")
        );
        for invalid in [
            "",
            "~",
            "~/",
            "note",
            "~other/file",
            "~/Coding",
            "~/Coding/",
            "~/Coding/.",
            "~/Coding/..",
            "~/missing/name",
            "~/Coding/bad\nname",
        ] {
            assert!(md(invalid).is_err(), "{invalid:?}");
        }
        assert!(!home.join("missing").exists());
    }

    #[test]
    fn typed_paths_reject_collisions_after_normalization_and_through_aliases() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let note = home.join("note.md");
        fs::write(&note, "original").unwrap();
        std::os::unix::fs::symlink(home, home.join("alias")).unwrap();
        std::os::unix::fs::symlink("missing", home.join("dangling.md")).unwrap();
        for name in ["~/note", "~/alias/note.html", "~/dangling.md"] {
            assert_eq!(
                new_path(name, Some(home), SaveTarget::Markdown)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::AlreadyExists
            );
        }
        assert_eq!(fs::read(&note).unwrap(), b"original");
        assert_eq!(
            new_path("~/alias/new", Some(home), SaveTarget::Markdown).unwrap(),
            dunce::canonicalize(home).unwrap().join("new.md")
        );
    }
}
