//! Software Vulkan fallback for the Linux DEB and AppImage.
//!
//! GPUI normally uses Vulkan or OpenGL. Both packages carry Mesa's lavapipe
//! driver and Vulkan loader in `usr/lib/markion-vulkan/`. On a retry Markion
//! re-execs with Vulkan selected and the loader pointed at the bundled driver,
//! because the dynamic linker reads `LD_LIBRARY_PATH` at process start.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

use std::{
    env,
    ffi::{OsStr, OsString},
    io,
    path::{Path, PathBuf},
};

/// `1`/`force` uses the bundled driver without trying the host one,
/// `0`/`off` disables the fallback; anything else is automatic.
pub(super) const MODE_ENV: &str = "MARKION_SOFTWARE_VULKAN";
/// Set on the re-exec'd process so the fallback runs at most once.
const ACTIVE_ENV: &str = "MARKION_SOFTWARE_VULKAN_ACTIVE";
const STACK_DIR: &str = "markion-vulkan";

fn icd_manifest() -> String {
    format!("lvp_icd.{}.json", env::consts::ARCH)
}

#[cfg(target_os = "linux")]
const PACMAN_RENDERER_STATE_ENV: &str = "MARKION_PACMAN_RENDERER_STATE";

#[cfg(target_os = "linux")]
pub(super) fn record_pacman_renderer_phase(phase: &str) {
    if let Some(path) = env::var_os(PACMAN_RENDERER_STATE_ENV)
        && let Err(error) = std::fs::write(path, phase)
    {
        tracing::warn!(%error, "could not report renderer progress to the pacman launcher");
    }
}

/// Return the initial renderer failure to the launcher before showing an alert.
/// A process that already opened its window keeps the normal error handling.
#[cfg(target_os = "linux")]
pub(super) fn request_pacman_renderer_retry() -> bool {
    let Some(path) = env::var_os(PACMAN_RENDERER_STATE_ENV) else {
        return false;
    };
    mark_pacman_renderer_failed(Path::new(&path))
}

#[cfg(any(target_os = "linux", test))]
fn mark_pacman_renderer_failed(path: &Path) -> bool {
    matches!(std::fs::read_to_string(path).as_deref(), Ok("initializing"))
        && std::fs::write(path, "failed").is_ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FallbackMode {
    Auto,
    Force,
    Disabled,
}

impl FallbackMode {
    fn parse(value: Option<&OsStr>) -> Self {
        let value = value
            .and_then(OsStr::to_str)
            .map(|value| value.trim().to_ascii_lowercase());
        match value.as_deref() {
            Some("1" | "force" | "on" | "true" | "yes") => Self::Force,
            Some("0" | "off" | "false" | "no" | "never") => Self::Disabled,
            _ => Self::Auto,
        }
    }

    pub(super) fn from_env() -> Self {
        Self::parse(env::var_os(MODE_ENV).as_deref())
    }
}

#[derive(Debug)]
pub(super) enum FallbackUnavailable {
    /// This process already runs on the bundled driver.
    AlreadyActive,
    Disabled,
    /// The install lacks a private Vulkan stack, or this is not Linux.
    NotBundled,
    ExecFailed(io::Error),
}

pub(super) fn software_stack_active() -> bool {
    env::var_os(ACTIVE_ENV).is_some()
}

/// The bundled stack directory for an executable at `<root>/usr/bin/markion`.
pub(super) fn bundled_stack_dir(exe: &Path) -> Option<PathBuf> {
    let dir = exe.parent()?.parent()?.join("lib").join(STACK_DIR);
    dir.join(icd_manifest()).is_file().then_some(dir)
}

pub(super) fn fallback_environment(
    stack: &Path,
    ld_library_path: Option<&OsStr>,
) -> Vec<(&'static str, OsString)> {
    let manifest = stack.join(icd_manifest()).into_os_string();
    let mut library_path = stack.as_os_str().to_os_string();
    if let Some(existing) = ld_library_path.filter(|path| !path.is_empty()) {
        library_path.push(":");
        library_path.push(existing);
    }
    vec![
        ("WGPU_BACKEND", "vulkan".into()),
        ("VK_DRIVER_FILES", manifest.clone()),
        ("VK_ICD_FILENAMES", manifest),
        // Host implicit layers (overlays, Mesa's device_select) were built for
        // the host driver; keep them out of the fallback.
        ("VK_LOADER_LAYERS_DISABLE", "~implicit~".into()),
        ("NODEVICE_SELECT", "1".into()),
        ("LD_LIBRARY_PATH", library_path),
        (ACTIVE_ENV, "1".into()),
    ]
}

/// Replaces the current process with a copy running on the bundled software
/// driver. Returns only when that is not possible.
pub(super) fn restart_on_software_stack() -> FallbackUnavailable {
    if software_stack_active() {
        return FallbackUnavailable::AlreadyActive;
    }
    if FallbackMode::from_env() == FallbackMode::Disabled {
        return FallbackUnavailable::Disabled;
    }
    restart_with_bundled_stack()
}

#[cfg(target_os = "linux")]
fn restart_with_bundled_stack() -> FallbackUnavailable {
    use std::os::unix::process::CommandExt as _;

    let exe = match env::current_exe() {
        Ok(exe) => exe,
        Err(error) => return FallbackUnavailable::ExecFailed(error),
    };
    let Some(stack) = bundled_stack_dir(&exe) else {
        return FallbackUnavailable::NotBundled;
    };
    tracing::warn!(
        stack = %stack.display(),
        "restarting Markion on the bundled software Vulkan driver (Mesa lavapipe)"
    );
    let mut args = env::args_os();
    let mut command = std::process::Command::new(&exe);
    if let Some(argv0) = args.next() {
        command.arg0(argv0);
    }
    command.args(args).envs(fallback_environment(
        &stack,
        env::var_os("LD_LIBRARY_PATH").as_deref(),
    ));
    FallbackUnavailable::ExecFailed(command.exec())
}

#[cfg(not(target_os = "linux"))]
fn restart_with_bundled_stack() -> FallbackUnavailable {
    FallbackUnavailable::NotBundled
}

/// Runs before GPUI starts: honors `MARKION_SOFTWARE_VULKAN=1` and records
/// when the process is already running on the bundled driver.
pub(super) fn prepare_startup() {
    if software_stack_active() {
        tracing::warn!(
            "rendering with the bundled software Vulkan driver (Mesa lavapipe); \
             software rendering was selected for this process"
        );
        return;
    }
    if FallbackMode::from_env() == FallbackMode::Force {
        let reason = restart_with_bundled_stack();
        tracing::warn!(
            ?reason,
            "{MODE_ENV}=1 is set but the bundled software Vulkan driver is unavailable; \
             using the host graphics stack"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pacman_renderer_failure_requests_retry_only_during_initialization() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("renderer-state");
        assert!(!mark_pacman_renderer_failed(&state));

        std::fs::write(&state, "initializing").unwrap();
        assert!(mark_pacman_renderer_failed(&state));
        assert_eq!(std::fs::read_to_string(&state).unwrap(), "failed");
        assert!(!mark_pacman_renderer_failed(&state));

        std::fs::write(&state, "ready").unwrap();
        assert!(!mark_pacman_renderer_failed(&state));
        assert_eq!(std::fs::read_to_string(&state).unwrap(), "ready");
    }

    #[test]
    fn mode_parsing_accepts_documented_values_and_defaults_to_auto() {
        for value in ["1", "force", " ON ", "true", "yes"] {
            assert_eq!(
                FallbackMode::parse(Some(OsStr::new(value))),
                FallbackMode::Force
            );
        }
        for value in ["0", "off", "False", "no", "never"] {
            assert_eq!(
                FallbackMode::parse(Some(OsStr::new(value))),
                FallbackMode::Disabled
            );
        }
        for value in ["", "auto", "2"] {
            assert_eq!(
                FallbackMode::parse(Some(OsStr::new(value))),
                FallbackMode::Auto
            );
        }
        assert_eq!(FallbackMode::parse(None), FallbackMode::Auto);
    }

    #[test]
    fn bundled_stack_is_found_next_to_the_appimage_binary_only() {
        let root = tempfile::tempdir().unwrap();
        let exe = root.path().join("usr/bin/markion");
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        assert_eq!(bundled_stack_dir(&exe), None);

        let stack = root.path().join("usr/lib/markion-vulkan");
        std::fs::create_dir_all(&stack).unwrap();
        assert_eq!(bundled_stack_dir(&exe), None, "manifest is required");

        std::fs::write(stack.join("lvp_icd.foreign.json"), "{}").unwrap();
        assert_eq!(bundled_stack_dir(&exe), None, "wrong CPU");
        std::fs::write(stack.join(icd_manifest()), "{}").unwrap();
        assert_eq!(bundled_stack_dir(&exe), Some(stack));
        assert_eq!(bundled_stack_dir(Path::new("markion")), None);
    }

    #[cfg(unix)]
    #[test]
    fn fallback_environment_points_the_loader_at_the_bundled_driver() {
        let stack = Path::new("/tmp/.mount_x/usr/lib/markion-vulkan");
        let env = fallback_environment(stack, Some(OsStr::new("/tmp/.mount_x/usr/lib")));
        let get = |name: &str| {
            env.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_str().unwrap().to_string())
        };
        let manifest = stack.join(icd_manifest());
        assert_eq!(get("WGPU_BACKEND").as_deref(), Some("vulkan"));
        assert_eq!(get("VK_DRIVER_FILES").as_deref(), manifest.to_str());
        assert_eq!(get("VK_ICD_FILENAMES").as_deref(), manifest.to_str());
        assert_eq!(
            get("LD_LIBRARY_PATH").as_deref(),
            Some("/tmp/.mount_x/usr/lib/markion-vulkan:/tmp/.mount_x/usr/lib")
        );
        assert_eq!(
            get("VK_LOADER_LAYERS_DISABLE").as_deref(),
            Some("~implicit~")
        );
        assert_eq!(get(ACTIVE_ENV).as_deref(), Some("1"));

        let env = fallback_environment(stack, Some(OsStr::new("")));
        let library_path = env
            .iter()
            .find(|(key, _)| *key == "LD_LIBRARY_PATH")
            .unwrap();
        assert_eq!(library_path.1, OsString::from(stack.as_os_str()));
    }
}
