//! Linux desktops without an XDG file chooser can still run a native dialog.

use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::PathBuf};

use anyhow::{Context as _, Result, ensure};
use ashpd::zbus::{self, fdo};
use gpui::{GraphicalEnvironment, PathPromptOptions};
use gpui_util::new_std_command;

// Only retry a missing service or feature. A cancellation, denial or error
// after the portal displayed its dialog must never open another chooser.
pub(super) fn portal_unavailable(error: &ashpd::Error) -> bool {
    let error = match error {
        ashpd::Error::PortalNotFound(_) | ashpd::Error::RequiresVersion(3, 1..=2) => return true,
        ashpd::Error::Zbus(e) | ashpd::Error::Portal(ashpd::PortalError::ZBus(e)) => e,
        _ => return false,
    };
    let fdo_error = match error {
        zbus::Error::FDO(e) => e.as_ref(),
        zbus::Error::MethodError(..) => &fdo::Error::from(error.clone()),
        zbus::Error::InputOutput(e) => {
            return matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
            );
        }
        _ => return false,
    };
    matches!(
        fdo_error,
        fdo::Error::ServiceUnknown(_)
            | fdo::Error::NameHasNoOwner(_)
            | fdo::Error::UnknownInterface(_)
            | fdo::Error::UnknownMethod(_)
            | fdo::Error::UnknownObject(_)
    )
}

pub(super) async fn choose_paths(
    options: &PathPromptOptions,
    environment: Option<GraphicalEnvironment>,
) -> Result<Option<Vec<PathBuf>>> {
    let mut command = new_std_command("zenity");
    if let Some(environment) = environment {
        environment.apply_to(&mut command);
    }
    command.args(["--file-selection", "--no-markup"]);
    if let Some(prompt) = &options.prompt {
        command.arg("--title").arg(prompt.as_str());
    }
    if options.directories {
        command.arg("--directory");
    }
    if options.multiple {
        // The default separator '|' is common in valid filenames.
        command.args(["--multiple", "--separator=\x1f"]);
    }
    let output = smol::process::Command::from(command)
        .kill_on_drop(true)
        .output()
        .await
        .context("FileChooser portal unavailable and failed to run zenity")?;
    if output.status.code() == Some(1) {
        return Ok(None);
    }
    ensure!(
        output.status.success(),
        "zenity exited with {}",
        output.status
    );

    // Remove only Zenity's final line feed. Spaces are part of the path.
    let bytes = output.stdout.strip_suffix(b"\n").unwrap_or(&output.stdout);
    let mut paths = Vec::new();
    for part in bytes.split(|b| options.multiple && *b == 0x1f) {
        let path = PathBuf::from(OsStr::from_bytes(part));
        ensure!(path.is_absolute(), "zenity returned an invalid path");
        paths.push(path);
    }
    Ok(Some(paths))
}
