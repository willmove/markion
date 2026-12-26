//! Periodic discovery, authenticated update staging and explicit restart handoff.
//!
//! Fetches the repository's latest published GitHub Release through the GitHub
//! REST API, compares its `tag_name` against `env!("CARGO_PKG_VERSION")`, and
//! surfaces the result through an actionable modal dialog:
//!
//! - newer version -> dialog offers signed install or browser download;
//! - same/older version -> "up to date";
//! - fetch or parse failure -> error dialog (no crash).
//!
//! Tagged builds with an embedded Minisign public key use authenticated
//! packages on Windows x86_64 (NSIS), macOS aarch64/x86_64 (updatable `.app`
//! bundles), Linux x86_64/aarch64 AppImage launches, DEB/RPM installations
//! and x86_64 pacman (via PolicyKit `pkexec`). Downloads are staged independently
//! of installation; only an explicit restart confirmation with clean documents
//! permits installation. Other packages retain browser downloads. No update
//! work invalidates version-cached Markdown state.

use super::*;
use anyhow::{Context as _, Result, anyhow};
use gpui::AnyWindowHandle;
use serde::Deserialize;
use std::collections::HashMap;
use std::env::consts;
use std::ops::ControlFlow;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::sync::OnceLock;

const UPDATE_ACKNOWLEDGE: &[(&str, Msg)] = &[("update-dialog-ok", Msg::DialogButtonOk)];
const UPDATE_AVAILABLE: &[(&str, Msg)] = &[
    ("update-dialog-download", Msg::DialogButtonDownloadUpdate),
    ("update-dialog-later", Msg::DialogButtonLater),
];
const UPDATE_FAILURE: &[(&str, Msg)] = &[
    ("update-dialog-download", Msg::DialogButtonDownloadManually),
    ("update-dialog-later", Msg::DialogButtonLater),
];
const UPDATE_READY: &[(&str, Msg)] = &[
    ("update-dialog-restart", Msg::DialogButtonRestartAndUpdate),
    ("update-dialog-later", Msg::DialogButtonLater),
];

/// GitHub's unauthenticated "Get the latest release" endpoint. GitHub Releases
/// remains the source of truth, and the shared HTTP helper supplies the
/// required Markion User-Agent header.
const GITHUB_LATEST_RELEASE_API_URL: &str =
    "https://api.github.com/repos/willmove/markion/releases/latest";

/// Human-facing latest Release page used when discovery or an exact platform
/// asset lookup fails. Keeping this separate from the API URL gives every
/// recoverable failure an actionable browser fallback.
const GITHUB_LATEST_RELEASE_URL: &str = "https://github.com/willmove/markion/releases/latest";

/// Signed update manifest endpoints in fallback order. The release workflow
/// publishes one manifest per host — the Aliyun OSS mirror and the GitHub
/// Release — and each manifest names the signed packages on its own host
/// with the identical minisign signature, so whichever endpoint succeeds can
/// serve the whole update from a single channel. OSS goes first: Markion's
/// mirror exists for networks where GitHub's release CDN
/// (`objects.githubusercontent.com`) is unreachable even though
/// `api.github.com` works, and the updater falls through to the next endpoint
/// on a network failure or non-success status. GitHub's API remains the
/// version authority for the initial update check.
#[cfg_attr(
    not(any(windows, target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
const OSS_SIGNED_UPDATE_MANIFEST_URL: &str =
    "https://marknice.oss-cn-heyuan.aliyuncs.com/markion-releases/latest/update.json";

/// GitHub-hosted fallback manifest for clients that cannot reach the OSS
/// mirror at all.
#[cfg_attr(
    not(any(windows, target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
const GITHUB_SIGNED_UPDATE_MANIFEST_URL: &str =
    "https://github.com/willmove/markion/releases/latest/download/update.json";

#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
const SIGNED_MANIFEST_TIMEOUT: Duration = Duration::from_secs(60);

#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
const SIGNED_PACKAGE_DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30 * 60);

/// Ordered manifest endpoints consumed by the signed updater and asserted by
/// the unit tests. Non-updating builds keep these reachable for the tests
/// without tripping the dead-code lint that CI's `-D warnings` rejects.
#[cfg_attr(
    not(any(windows, target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
fn signed_update_manifest_endpoints() -> [&'static str; 2] {
    [
        OSS_SIGNED_UPDATE_MANIFEST_URL,
        GITHUB_SIGNED_UPDATE_MANIFEST_URL,
    ]
}

/// Subset of GitHub's release response used by the update checker. Serde
/// ignores the API's other fields, keeping this model resilient to additions.
#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: String,
    assets: Vec<GitHubReleaseAsset>,
}

#[derive(Debug, Deserialize)]
struct GitHubReleaseAsset {
    name: String,
    browser_download_url: String,
}

/// Outcome of a single update check. Built off the UI thread, then applied on
/// the app context to set `status` and show an update dialog.
#[derive(Debug)]
enum UpdateCheckOutcome {
    UpToDate,
    Available { version: String, url: String },
    Failed { error: String, manual_url: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UpdatePrimaryAction {
    SignedInstall,
    BrowserDownload,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LinuxPackageManager {
    Deb,
    #[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
    Rpm,
    Pacman,
}

impl LinuxPackageManager {
    /// Keep the signed manifest key and manual download suffix in sync.
    fn release_asset(self, arch: &str) -> Option<(&'static str, &'static str)> {
        match (self, arch) {
            (Self::Deb, "x86_64") => Some(("linux-x86_64-deb", "_amd64.deb")),
            (Self::Deb, "aarch64") => Some(("linux-aarch64-deb", "_arm64.deb")),
            (Self::Rpm, "x86_64") => Some(("linux-x86_64-rpm", "_x86_64.rpm")),
            (Self::Rpm, "aarch64") => Some(("linux-aarch64-rpm", "_aarch64.rpm")),
            (Self::Pacman, "x86_64") => Some(("linux-x86_64-pacman", "-x86_64.pkg.tar.zst")),
            _ => None,
        }
    }

    #[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
    fn expected_format(self) -> &'static str {
        match self {
            Self::Deb => "deb",
            Self::Rpm => "rpm",
            Self::Pacman => "pacman",
        }
    }

    #[cfg(target_os = "linux")]
    fn staging_filename(self) -> &'static str {
        match self {
            Self::Deb => "markion-update.deb",
            Self::Rpm => "markion-update.rpm",
            Self::Pacman => "markion-update.pkg.tar.zst",
        }
    }

    #[cfg(target_os = "linux")]
    fn staging_suffix(self) -> &'static str {
        match self {
            Self::Deb => ".deb",
            Self::Rpm => ".rpm",
            Self::Pacman => ".pkg.tar.zst",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
enum SignedUpdateKind {
    WindowsNsis,
    LinuxAppImage,
    LinuxSystemPackage(LinuxPackageManager),
    MacOsAppBundle,
}

#[derive(Debug, Clone, Copy)]
struct UpdateEnvironment<'a> {
    os: &'a str,
    arch: &'a str,
    public_key: Option<&'a str>,
    appimage: Option<&'a str>,
    linux_package: Option<LinuxPackageManager>,
    macos_updatable_bundle: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
struct LinuxSystemInstall {
    manager: LinuxPackageManager,
    pkexec_ready: bool,
}

fn configured_update_public_key() -> Option<&'static str> {
    if markion::LOCAL_PREVIEW {
        return None;
    }
    option_env!("MARKION_UPDATE_PUBLIC_KEY")
        .map(str::trim)
        .filter(|key| !key.is_empty())
}

/// True when this process was launched through an AppImage runtime, which
/// exports `APPIMAGE` pointing at the .AppImage file on disk — exactly the
/// file the signed updater replaces.
fn running_as_appimage() -> bool {
    std::env::var("APPIMAGE").is_ok_and(|path| !path.trim().is_empty())
}

/// Resolves the concrete signed self-update mechanism for an environment, or
/// `None` when the build must keep the browser-download fallback.
fn signed_update_kind_for(env: UpdateEnvironment<'_>) -> Option<SignedUpdateKind> {
    let has_key = env.public_key.is_some_and(|key| !key.trim().is_empty());
    if !has_key {
        return None;
    }
    match (env.os, env.arch) {
        ("windows", "x86_64") => Some(SignedUpdateKind::WindowsNsis),
        ("linux", "x86_64" | "aarch64") => {
            if env.appimage.is_some_and(|path| !path.trim().is_empty()) {
                Some(SignedUpdateKind::LinuxAppImage)
            } else {
                env.linux_package
                    .filter(|manager| manager.release_asset(env.arch).is_some())
                    .map(SignedUpdateKind::LinuxSystemPackage)
            }
        }
        ("macos", "aarch64" | "x86_64") if env.macos_updatable_bundle => {
            Some(SignedUpdateKind::MacOsAppBundle)
        }
        _ => None,
    }
}

/// Decides the primary update action for a given runtime environment.
#[cfg(test)]
fn update_primary_action_for_env(env: UpdateEnvironment<'_>) -> UpdatePrimaryAction {
    if signed_update_kind_for(env).is_some() {
        UpdatePrimaryAction::SignedInstall
    } else {
        UpdatePrimaryAction::BrowserDownload
    }
}

fn current_signed_update_kind() -> Option<SignedUpdateKind> {
    let linux_package = detect_linux_system_install()
        .filter(|install| install.pkexec_ready)
        .map(|install| install.manager);
    let macos_updatable_bundle = current_macos_updatable_bundle().is_some();
    signed_update_kind_for(UpdateEnvironment {
        os: consts::OS,
        arch: consts::ARCH,
        public_key: configured_update_public_key(),
        appimage: std::env::var("APPIMAGE").ok().as_deref(),
        linux_package,
        macos_updatable_bundle,
    })
}

fn current_update_primary_action() -> UpdatePrimaryAction {
    if current_signed_update_kind().is_some() {
        UpdatePrimaryAction::SignedInstall
    } else {
        UpdatePrimaryAction::BrowserDownload
    }
}

/// Session-scoped update state. Only one operation or prompt can own the flow.
#[derive(Default)]
pub(super) struct UpdateState {
    busy: bool,
    prompt_open: bool,
    pub(super) installing: bool,
    ready: Option<Arc<ReadyUpdate>>,
}

impl UpdateState {
    fn can_check(&self) -> bool {
        !self.busy && !self.prompt_open && !self.installing && self.ready.is_none()
    }

    fn should_check(
        &self,
        last: Option<&str>,
        now: time::OffsetDateTime,
        startup_override: bool,
    ) -> bool {
        self.can_check() && (startup_override || update_check_due(last, now))
    }
}

struct ReadyUpdate {
    version: String,
    manual_url: String,
    package: PreparedUpdate,
}

enum PreparedUpdate {
    #[cfg(any(windows, target_os = "linux"))]
    Packager {
        metadata: cargo_packager_updater::Update,
        file: tempfile::TempPath,
        digest: [u8; 32],
    },
    #[cfg(target_os = "linux")]
    LinuxSystem {
        manager: LinuxPackageManager,
        file: tempfile::TempPath,
        digest: [u8; 32],
    },
    #[cfg(target_os = "macos")]
    MacOsApp {
        bundle_path: PathBuf,
        file: tempfile::TempPath,
        digest: [u8; 32],
    },
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    Unsupported,
}

const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(5 * 60 * 60);

fn update_check_due(last: Option<&str>, now: time::OffsetDateTime) -> bool {
    let Some(checked) = last.and_then(|s| {
        time::OffsetDateTime::parse(s, &time::format_description::well_known::Rfc3339).ok()
    }) else {
        return true;
    };
    let elapsed = now - checked;
    elapsed.is_negative()
        || elapsed >= time::Duration::seconds(UPDATE_CHECK_INTERVAL.as_secs() as i64)
}

impl MarkionApp {
    pub(super) fn toggle_automatic_update_downloads(&mut self, cx: &mut Context<Self>) {
        self.automatically_download_updates = !self.automatically_download_updates;
        self.persist_preferences();
        cx.notify();
    }

    pub(super) fn supports_signed_updates(&self) -> bool {
        current_update_primary_action() == UpdatePrimaryAction::SignedInstall
    }

    pub(super) fn arm_update_checks(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Unit tests and the isolated native replay must never contact releases.
        if cfg!(test) || markion::LOCAL_PREVIEW || env::var_os("MARKION_NATIVE_SMOKE_DIR").is_some()
        {
            return;
        }
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(10))
                .await;
            let mut startup = true;
            loop {
                if this
                    .update(cx, |app, cx| {
                        if app.update_state.should_check(
                            app.last_update_check.as_deref(),
                            time::OffsetDateTime::now_utc(),
                            startup && app.check_for_updates_on_startup,
                        ) {
                            app.begin_update_check(false, handle, cx);
                        }
                    })
                    .is_err()
                {
                    break;
                }
                startup = false;
                // A short wake interval also handles sleep/resume and wall-clock changes.
                cx.background_executor()
                    .timer(Duration::from_secs(60))
                    .await;
            }
        })
        .detach();
    }

    pub(super) fn check_for_updates(
        &mut self,
        _: &CheckForUpdates,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_menu = None;
        cx.notify();
        if self.update_state.busy || self.update_state.prompt_open {
            return;
        }
        let handle = window.window_handle();
        if self.update_state.ready.is_some() {
            self.prompt_update_ready(handle, cx);
        } else {
            self.begin_update_check(true, handle, cx);
        }
    }

    fn begin_update_check(
        &mut self,
        manual: bool,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        if !self.update_state.can_check() {
            return;
        }
        self.update_state.busy = true;
        self.last_update_check = time::OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .ok();
        self.persist_preferences();
        if manual {
            self.status = self.tr(Msg::StatusUpdateChecking).into();
            cx.notify();
        }
        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    match fetch_latest_release(GITHUB_LATEST_RELEASE_API_URL) {
                        Ok(release) => compare_with_running(&release),
                        Err(err) => UpdateCheckOutcome::Failed {
                            error: err.to_string(),
                            manual_url: GITHUB_LATEST_RELEASE_URL.to_string(),
                        },
                    }
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.update_state.busy = false;
                match outcome {
                    UpdateCheckOutcome::UpToDate if manual => {
                        app.show_update_up_to_date(handle, cx);
                    }
                    UpdateCheckOutcome::Available { version, url } => {
                        app.status =
                            tf(app.language, Msg::StatusUpdateAvailable, &[&version]).into();
                        if app.automatically_download_updates && app.supports_signed_updates() {
                            app.download_update(version, url, manual, handle, cx);
                        } else {
                            app.prompt_update_available(version, url, handle, cx);
                        }
                    }
                    UpdateCheckOutcome::Failed { error, manual_url } if manual => {
                        app.show_update_check_failure(error, manual_url, handle, cx);
                    }
                    UpdateCheckOutcome::Failed { error, .. } => {
                        tracing::warn!(%error, "background update check failed");
                    }
                    UpdateCheckOutcome::UpToDate => {}
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn show_update_prompt(
        &mut self,
        handle: AnyWindowHandle,
        title: Msg,
        detail: SharedString,
        choices: &'static [(&'static str, Msg)],
        on_confirm: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.update_state.prompt_open {
            return;
        }
        self.update_state.prompt_open = true;
        cx.notify();
        cx.spawn(async move |this, cx| {
            // A check can complete while a document-close confirmation has focus.
            let answer = loop {
                let prompt = this.update(cx, |app, cx| {
                    handle.update(cx, |_, window, cx| {
                        if let Some(dismissed) = window.prompt_dismissal() {
                            return ControlFlow::Continue(dismissed);
                        }
                        ControlFlow::Break(app.show_themed_prompt(
                            "update-dialog",
                            app.tr(title).into(),
                            detail.clone(),
                            choices,
                            window,
                            cx,
                        ))
                    })
                });
                match prompt {
                    Ok(Ok(ControlFlow::Continue(dismissed))) => dismissed.await,
                    Ok(Ok(ControlFlow::Break(answer))) => break answer.await,
                    _ => break None,
                }
            };
            let _ = this.update(cx, |app, cx| {
                app.update_state.prompt_open = false;
                cx.notify();
                if answer == Some(0) {
                    on_confirm(app, cx);
                }
            });
        })
        .detach();
    }

    fn show_update_up_to_date(&mut self, handle: AnyWindowHandle, cx: &mut Context<Self>) {
        self.status = self.tr(Msg::StatusUpdateUpToDate).into();
        self.show_update_prompt(
            handle,
            Msg::DialogUpToDateTitle,
            self.tr(Msg::DialogUpToDateDetail).into(),
            UPDATE_ACKNOWLEDGE,
            |_, _| {},
            cx,
        );
    }

    fn show_update_check_failure(
        &mut self,
        error: String,
        url: String,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        self.status = tf(self.language, Msg::StatusUpdateCheckFailed, &[&error]).into();
        let detail = tf(self.language, Msg::DialogUpdateCheckFailedDetail, &[&error]);
        self.prompt_update_failure(Msg::DialogUpdateCheckFailedTitle, detail, url, handle, cx);
    }

    fn prompt_update_failure(
        &mut self,
        title: Msg,
        detail: String,
        url: String,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        self.show_update_prompt(
            handle,
            title,
            detail.into(),
            UPDATE_FAILURE,
            move |_, cx| cx.open_url(&url),
            cx,
        );
    }

    fn prompt_update_available(
        &mut self,
        version: String,
        url: String,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        let action = current_update_primary_action();
        let detail = tf(self.language, Msg::DialogUpdateAvailableDetail, &[&version]);
        self.show_update_prompt(
            handle,
            Msg::DialogUpdateAvailableTitle,
            detail.into(),
            UPDATE_AVAILABLE,
            move |app, cx| match action {
                UpdatePrimaryAction::BrowserDownload => cx.open_url(&url),
                UpdatePrimaryAction::SignedInstall => {
                    app.download_update(version, url, true, handle, cx)
                }
            },
            cx,
        );
    }

    fn download_update(
        &mut self,
        version: String,
        url: String,
        manual: bool,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        if !self.update_state.can_check() {
            return;
        }
        self.update_state.busy = true;
        self.status = tf(self.language, Msg::StatusUpdateDownloading, &[&version]).into();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    prepare_signed_update(&version)
                        .map(|package| ReadyUpdate {
                            version,
                            manual_url: url.clone(),
                            package,
                        })
                        .map_err(|error| (format!("{error:#}"), url))
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.update_state.busy = false;
                match result {
                    Ok(ready) => {
                        app.update_state.ready = Some(Arc::new(ready));
                        app.prompt_update_ready(handle, cx);
                    }
                    Err((error, url)) if manual => {
                        app.show_update_install_failure(error, url, handle, cx)
                    }
                    Err((error, _)) => {
                        tracing::warn!(%error, "automatic update download failed");
                        app.status =
                            tf(app.language, Msg::StatusUpdateInstallFailed, &[&error]).into();
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn prompt_update_ready(&mut self, handle: AnyWindowHandle, cx: &mut Context<Self>) {
        if self.update_state.busy || self.update_state.prompt_open {
            return;
        }
        let Some(ready) = self.update_state.ready.as_ref() else {
            return;
        };
        let detail = tf(
            self.language,
            Msg::DialogUpdateReadyDetail,
            &[&ready.version],
        );
        self.status = tf(self.language, Msg::StatusUpdateReady, &[&ready.version]).into();
        self.show_update_prompt(
            handle,
            Msg::DialogUpdateReadyTitle,
            detail.into(),
            UPDATE_READY,
            move |app, cx| app.install_ready_update(handle, cx),
            cx,
        );
    }

    fn update_documents_are_clean(
        &mut self,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.tabs.iter().any(EditorTab::is_dirty) {
            return true;
        }
        self.show_update_prompt(
            handle,
            Msg::DialogUpdateSaveFirstTitle,
            self.tr(Msg::DialogUpdateSaveFirstDetail).into(),
            UPDATE_ACKNOWLEDGE,
            |_, _| {},
            cx,
        );
        false
    }

    fn install_ready_update(&mut self, handle: AnyWindowHandle, cx: &mut Context<Self>) {
        if self.update_state.busy || !self.update_documents_are_clean(handle, cx) {
            return;
        }
        let Some(ready) = self.update_state.ready.clone() else {
            return;
        };
        self.update_state.busy = true;
        cx.spawn(async move |this, cx| {
            let package = ready.clone();
            let result = cx
                .background_executor()
                .spawn(async move { read_verified_package(&package.package) })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.update_state.busy = false;
                match result {
                    Ok(bytes) => {
                        // Recheck after disk I/O, since the user may have typed while it ran.
                        if !app.update_documents_are_clean(handle, cx) {
                            return;
                        }
                        app.update_state.busy = true;
                        app.update_state.installing = true;
                        app.status = app.tr(Msg::StatusUpdateInstalling).into();
                        if let Ok(bounds) = handle.update(cx, |_, window, cx| {
                            window.blur(cx);
                            window.window_bounds()
                        }) {
                            app.apply_window_bounds(bounds);
                        }
                        app.remember_reading();
                        app.flush_layout();
                        app.sync_and_persist_session();
                        app.persist_preferences();
                        cx.notify();
                        cx.spawn(async move |this, cx| {
                            let package = ready.clone();
                            let result = cx
                                .background_executor()
                                .spawn(
                                    async move { install_prepared_update(&package.package, bytes) },
                                )
                                .await;
                            let _ = this.update(cx, |app, cx| {
                                app.update_state.busy = false;
                                app.update_state.installing = false;
                                let focus = app.focus_handle.clone();
                                let _ = handle.update(cx, |_, window, cx| window.focus(&focus, cx));
                                match result {
                                    Ok(()) => app.finish_signed_update(&ready, handle, cx),
                                    Err(error) => app.show_update_install_failure(
                                        format!("{error:#}"),
                                        ready.manual_url.clone(),
                                        handle,
                                        cx,
                                    ),
                                }
                                cx.notify();
                            });
                        })
                        .detach();
                    }
                    Err(error) => {
                        app.update_state.ready = None;
                        app.show_update_install_failure(
                            format!("{error:#}"),
                            ready.manual_url.clone(),
                            handle,
                            cx,
                        );
                    }
                }
            });
        })
        .detach();
    }

    fn show_update_install_failure(
        &mut self,
        error: String,
        url: String,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        self.status = tf(self.language, Msg::StatusUpdateInstallFailed, &[&error]).into();
        let detail = tf(
            self.language,
            Msg::DialogUpdateInstallFailedDetail,
            &[&error],
        );
        self.prompt_update_failure(Msg::DialogUpdateInstallFailedTitle, detail, url, handle, cx);
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn show_manual_restart_notice(&mut self, handle: AnyWindowHandle, cx: &mut Context<Self>) {
        self.update_state.ready = None;
        self.status = self.tr(Msg::StatusUpdateInstalledRestart).into();
        self.show_update_prompt(
            handle,
            Msg::DialogUpdateInstalledTitle,
            self.tr(Msg::DialogUpdateInstalledRestartDetail).into(),
            UPDATE_ACKNOWLEDGE,
            |_, _| {},
            cx,
        );
    }

    fn finish_signed_update(
        &mut self,
        ready: &ReadyUpdate,
        handle: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        #[cfg(target_os = "linux")]
        {
            let relaunched = match &ready.package {
                PreparedUpdate::Packager { .. } => std::env::var("APPIMAGE")
                    .ok()
                    .filter(|p| !p.trim().is_empty())
                    .is_some_and(|p| std::process::Command::new(p).spawn().is_ok()),
                PreparedUpdate::LinuxSystem { .. } => relaunch_linux_system_package(),
            };
            if relaunched {
                cx.quit();
            } else {
                self.show_manual_restart_notice(handle, cx);
            }
        }
        #[cfg(target_os = "macos")]
        {
            let relaunched = match &ready.package {
                PreparedUpdate::MacOsApp { bundle_path, .. } => {
                    std::process::Command::new("/usr/bin/open")
                        .args(["-n"])
                        .arg(bundle_path)
                        .spawn()
                        .is_ok()
                }
            };
            if relaunched {
                cx.quit();
            } else {
                self.show_manual_restart_notice(handle, cx);
            }
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = (ready, handle);
            cx.quit();
        }
    }
}

#[derive(Debug, Deserialize)]
#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
struct SignedUpdateManifest {
    version: String,
    #[serde(default)]
    platforms: HashMap<String, SignedManifestEntry>,
    #[serde(default)]
    system_packages: HashMap<String, SignedManifestEntry>,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq)]
#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
struct SignedManifestEntry {
    url: String,
    signature: String,
    format: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
enum ManifestSection {
    #[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
    Platforms,
    #[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
    SystemPackages,
}

#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
fn select_manifest_entry<'a>(
    manifest: &'a SignedUpdateManifest,
    section: ManifestSection,
    key: &str,
    expected_format: &str,
) -> Result<&'a SignedManifestEntry> {
    let entries = match section {
        ManifestSection::Platforms => &manifest.platforms,
        ManifestSection::SystemPackages => &manifest.system_packages,
    };
    let entry = entries
        .get(key)
        .ok_or_else(|| anyhow!("signed manifest is missing an entry for {key}"))?;
    if !entry.format.eq_ignore_ascii_case(expected_format) {
        return Err(anyhow!(
            "signed manifest format {:?} for {key} does not match expected {:?}",
            entry.format,
            expected_format
        ));
    }
    let url = entry.url.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(anyhow!(
            "signed manifest URL for {key} must be an HTTP(S) URL"
        ));
    }
    if entry.signature.trim().is_empty() {
        return Err(anyhow!("signed manifest signature for {key} is empty"));
    }
    Ok(entry)
}

#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
fn decode_base64_utf8(input: &str, label: &str) -> Result<String> {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(input.trim())
        .with_context(|| format!("decoding base64 {label}"))?;
    String::from_utf8(bytes).with_context(|| format!("{label} is not valid UTF-8"))
}

/// Verifies a payload against a base64-encoded Minisign signature and public
/// key (the exact wire format produced by `cargo packager signer sign`).
#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
fn verify_minisign_signature(
    payload: &[u8],
    signature_b64: &str,
    public_key_b64: &str,
) -> Result<()> {
    let pub_key_text = decode_base64_utf8(public_key_b64, "updater public key")?;
    let public_key = minisign_verify::PublicKey::decode(&pub_key_text)
        .map_err(|err| anyhow!("invalid updater public key: {err}"))?;
    let signature_text = decode_base64_utf8(signature_b64, "update signature")?;
    let signature = minisign_verify::Signature::decode(&signature_text)
        .map_err(|err| anyhow!("invalid update signature: {err}"))?;
    public_key
        .verify(payload, &signature, true)
        .map_err(|err| anyhow!("update signature verification failed: {err}"))?;
    Ok(())
}

/// Fetches the signed manifest from the ordered endpoints (OSS first, GitHub
/// fallback), commits to the first usable manifest end to end, downloads the
/// target package from that manifest's URL, and verifies its Minisign signature.
#[cfg_attr(
    not(any(target_os = "linux", target_os = "macos", test)),
    allow(dead_code)
)]
fn fetch_and_verify_signed_package(
    endpoints: &[&str],
    expected_version: &str,
    section: ManifestSection,
    key: &str,
    expected_format: &str,
    expected_suffix: &str,
    public_key: &str,
) -> Result<Vec<u8>> {
    let mut manifest = None;
    let mut last_error = None;
    for endpoint in endpoints {
        match network::fetch_url_bytes_with_timeout(endpoint, SIGNED_MANIFEST_TIMEOUT).and_then(
            |bytes| {
                serde_json::from_slice::<SignedUpdateManifest>(&bytes)
                    .with_context(|| format!("parsing signed update manifest from {endpoint}"))
            },
        ) {
            Ok(parsed) => {
                manifest = Some(parsed);
                break;
            }
            Err(err) => {
                tracing::warn!(%endpoint, error = %err, "signed update manifest endpoint failed");
                last_error = Some(err);
            }
        }
    }
    let manifest = manifest.ok_or_else(|| {
        last_error.unwrap_or_else(|| anyhow!("no signed update manifest endpoints configured"))
    })?;
    ensure_update_version(expected_version, &manifest.version)?;
    let entry = select_manifest_entry(&manifest, section, key, expected_format)?;
    if !entry.url.trim().ends_with(expected_suffix) {
        return Err(anyhow!("signed manifest URL does not match {key}"));
    }
    let bytes =
        network::fetch_url_bytes_with_timeout(entry.url.trim(), SIGNED_PACKAGE_DOWNLOAD_TIMEOUT)
            .context("downloading signed update package")?;
    verify_minisign_signature(&bytes, &entry.signature, public_key)?;
    Ok(bytes)
}

#[cfg(any(windows, target_os = "linux", target_os = "macos"))]
fn stage_verified_bytes(bytes: &[u8], suffix: &str) -> Result<(tempfile::TempPath, [u8; 32])> {
    use sha2::{Digest, Sha256};
    use std::io::Write;
    let digest = Sha256::digest(bytes).into();
    let mut file = tempfile::Builder::new()
        .prefix("markion-update-")
        .suffix(suffix)
        .tempfile()?;
    file.write_all(bytes)
        .context("staging authenticated update")?;
    file.flush()?;
    Ok((file.into_temp_path(), digest))
}

#[cfg(any(windows, target_os = "linux"))]
fn prepare_packager_update(expected_version: &str, public_key: &str) -> Result<PreparedUpdate> {
    use cargo_packager_updater::{Config, UpdaterBuilder, semver::Version, url::Url};

    let current = Version::parse(env!("CARGO_PKG_VERSION"))?;
    let endpoints = signed_update_manifest_endpoints()
        .into_iter()
        .map(|u| Url::parse(u).context("parsing update manifest URL"))
        .collect::<Result<Vec<_>>>()?;
    let config = Config {
        endpoints,
        pubkey: public_key.into(),
        windows: None,
    };
    let mut update = UpdaterBuilder::new(current, config)
        .timeout(Duration::from_secs(60))
        .build()?
        .check()
        .context("checking signed update manifest")?
        .ok_or_else(|| anyhow!("the signed manifest contains no newer version"))?;
    ensure_update_version(expected_version, &update.version)?;
    #[cfg(windows)]
    if !matches!(update.format, cargo_packager_updater::UpdateFormat::Nsis) {
        return Err(anyhow!(
            "the signed Windows update is not an NSIS installer"
        ));
    }
    #[cfg(target_os = "linux")]
    if !matches!(
        update.format,
        cargo_packager_updater::UpdateFormat::AppImage
    ) || !update
        .download_url
        .path()
        .ends_with(&format!("_{}.AppImage", consts::ARCH))
    {
        return Err(anyhow!(
            "the signed Linux update is not a compatible AppImage"
        ));
    }
    update.timeout = Some(Duration::from_secs(30 * 60));
    let bytes = update
        .download()
        .context("downloading and authenticating update")?;
    let suffix = if cfg!(windows) { ".exe" } else { ".AppImage" };
    let (file, digest) = stage_verified_bytes(&bytes, suffix)?;
    Ok(PreparedUpdate::Packager {
        metadata: update,
        file,
        digest,
    })
}

#[cfg(target_os = "linux")]
fn prepare_linux_system_update(
    expected_version: &str,
    public_key: &str,
    manager: LinuxPackageManager,
) -> Result<PreparedUpdate> {
    let endpoints = signed_update_manifest_endpoints();
    let (key, suffix) = manager
        .release_asset(consts::ARCH)
        .ok_or_else(|| anyhow!("unsupported Linux package architecture"))?;
    let bytes = fetch_and_verify_signed_package(
        &endpoints,
        expected_version,
        ManifestSection::SystemPackages,
        key,
        manager.expected_format(),
        suffix,
        public_key,
    )?;
    let (file, digest) = stage_verified_bytes(&bytes, manager.staging_suffix())?;
    Ok(PreparedUpdate::LinuxSystem {
        manager,
        file,
        digest,
    })
}

#[cfg(target_os = "macos")]
fn prepare_macos_app_update(expected_version: &str, public_key: &str) -> Result<PreparedUpdate> {
    let bundle_path = current_macos_updatable_bundle()
        .ok_or_else(|| anyhow!("Markion is not running from an updatable macOS .app bundle"))?;
    let platform_key = match consts::ARCH {
        "aarch64" => "macos-aarch64",
        "x86_64" => "macos-x86_64",
        other => return Err(anyhow!("unsupported macOS architecture: {other}")),
    };
    let endpoints = signed_update_manifest_endpoints();
    let bytes = fetch_and_verify_signed_package(
        &endpoints,
        expected_version,
        ManifestSection::Platforms,
        platform_key,
        "app",
        ".app.tar.gz",
        public_key,
    )?;
    let (file, digest) = stage_verified_bytes(&bytes, ".app.tar.gz")?;
    Ok(PreparedUpdate::MacOsApp {
        bundle_path,
        file,
        digest,
    })
}

fn prepare_signed_update(expected_version: &str) -> Result<PreparedUpdate> {
    let kind = current_signed_update_kind()
        .ok_or_else(|| anyhow!("this installation cannot apply signed updates"))?;
    let public_key =
        configured_update_public_key().ok_or_else(|| anyhow!("missing updater public key"))?;
    match kind {
        #[cfg(windows)]
        SignedUpdateKind::WindowsNsis => prepare_packager_update(expected_version, public_key),
        #[cfg(target_os = "linux")]
        SignedUpdateKind::LinuxAppImage => prepare_packager_update(expected_version, public_key),
        #[cfg(target_os = "linux")]
        SignedUpdateKind::LinuxSystemPackage(manager) => {
            prepare_linux_system_update(expected_version, public_key, manager)
        }
        #[cfg(target_os = "macos")]
        SignedUpdateKind::MacOsAppBundle => prepare_macos_app_update(expected_version, public_key),
        #[allow(unreachable_patterns)]
        _ => Err(anyhow!("signed updates unsupported")),
    }
}

fn ensure_update_version(expected: &str, actual: &str) -> Result<()> {
    let actual_clean = actual.strip_prefix('v').unwrap_or(actual);
    if parse_semver(expected).is_none() || parse_semver(expected) != parse_semver(actual_clean) {
        return Err(anyhow!(
            "signed manifest version {actual} does not match discovered release {expected}"
        ));
    }
    Ok(())
}

fn read_verified_package(package: &PreparedUpdate) -> Result<Vec<u8>> {
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    {
        use sha2::{Digest, Sha256};
        let (path, expected_digest): (&Path, [u8; 32]) = match package {
            #[cfg(any(windows, target_os = "linux"))]
            PreparedUpdate::Packager { file, digest, .. } => (file.as_ref(), *digest),
            #[cfg(target_os = "linux")]
            PreparedUpdate::LinuxSystem { file, digest, .. } => (file.as_ref(), *digest),
            #[cfg(target_os = "macos")]
            PreparedUpdate::MacOsApp { file, digest, .. } => (file.as_ref(), *digest),
        };
        let bytes = fs::read(path).context("reading staged update")?;
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        if digest != expected_digest {
            return Err(anyhow!("staged update changed after authentication"));
        }
        Ok(bytes)
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        let _ = package;
        Err(anyhow!("signed updates unsupported"))
    }
}

#[cfg(windows)]
fn install_prepared_update(package: &PreparedUpdate, bytes: Vec<u8>) -> Result<()> {
    use std::{io::Write, os::windows::process::CommandExt};
    // Use authenticated bytes in a fresh executable, avoiding the library's
    // PowerShell launcher and unconditional process::exit before state flush.
    let PreparedUpdate::Packager { metadata, .. } = package;
    let _ = metadata;
    let mut file = tempfile::Builder::new()
        .prefix("markion-install-")
        .suffix(".exe")
        .tempfile()?;
    file.write_all(&bytes)?;
    let (file, path) = file.keep()?;
    drop(file);
    if let Err(error) = std::process::Command::new(&path)
        .args(["/P", "/R"])
        .creation_flags(0x08000000)
        .spawn()
    {
        let _ = fs::remove_file(&path);
        return Err(error).context("starting verified NSIS installer");
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn install_prepared_update(package: &PreparedUpdate, bytes: Vec<u8>) -> Result<()> {
    match package {
        PreparedUpdate::Packager { metadata, .. } => {
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| metadata.install(bytes)))
            {
                Ok(result) => result.context("installing authenticated AppImage"),
                Err(_) => Err(anyhow!("the verified update could not be installed")),
            }
        }
        PreparedUpdate::LinuxSystem { manager, .. } => {
            install_linux_system_package(*manager, bytes)
        }
    }
}

#[cfg(target_os = "macos")]
fn install_prepared_update(package: &PreparedUpdate, bytes: Vec<u8>) -> Result<()> {
    let PreparedUpdate::MacOsApp { bundle_path, .. } = package;
    install_macos_app_bundle(bundle_path, bytes)
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn install_prepared_update(_: &PreparedUpdate, _: Vec<u8>) -> Result<()> {
    Err(anyhow!("signed updates unsupported"))
}

// ---------------------------------------------------------------------------
// macOS `.app` bundle detection and replacement helpers
// ---------------------------------------------------------------------------

/// Extracts `<bundle>.app` from an executable path `<bundle>.app/Contents/MacOS/<bin>`.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn macos_app_bundle_from_exe(exe: &Path) -> Option<PathBuf> {
    let macos_dir = exe.parent()?;
    if macos_dir.file_name()?.to_str()? != "MacOS" {
        return None;
    }
    let contents_dir = macos_dir.parent()?;
    if contents_dir.file_name()?.to_str()? != "Contents" {
        return None;
    }
    let bundle_dir = contents_dir.parent()?;
    let ext = bundle_dir.extension()?.to_str()?;
    if !ext.eq_ignore_ascii_case("app") {
        return None;
    }
    Some(bundle_dir.to_path_buf())
}

/// True when macOS Gatekeeper launched the app from a randomized App
/// Translocation mount, where in-place replacement cannot update the real app.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn macos_bundle_is_translocated(bundle: &Path) -> bool {
    bundle
        .components()
        .any(|component| component.as_os_str() == "AppTranslocation")
}

/// Locates the extracted `.app` directory inside an unpacked macOS updater
/// archive and verifies it contains the Markion executable.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn find_extracted_macos_app(extract_dir: &Path) -> Result<PathBuf> {
    let preferred = extract_dir.join("Markion.app");
    let app_dir = if preferred.is_dir() {
        preferred
    } else {
        let mut candidates = Vec::new();
        for entry in fs::read_dir(extract_dir).context("scanning extracted macOS update")? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir()
                && path
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
            {
                candidates.push(path);
            }
        }
        if candidates.len() != 1 {
            return Err(anyhow!(
                "expected one .app bundle in macOS update archive, found {}",
                candidates.len()
            ));
        }
        candidates.pop().unwrap()
    };
    let binary = app_dir.join("Contents").join("MacOS").join("markion");
    if !binary.is_file() {
        return Err(anyhow!(
            "extracted macOS app bundle is missing Contents/MacOS/markion"
        ));
    }
    Ok(app_dir)
}

/// AppleScript that swaps a protected `.app` bundle via `on run argv` and
/// `quoted form of`, avoiding string interpolation hazards and rolling back
/// to the backup bundle if `ditto` fails.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn macos_osascript_replace_script() -> &'static str {
    "on run argv\n\
       set targetApp to item 1 of argv\n\
       set newApp to item 2 of argv\n\
       set backupApp to item 3 of argv\n\
       set installCmd to \"rm -rf \" & quoted form of backupApp & \" && mv \" & quoted form of targetApp & \" \" & quoted form of backupApp & \" && if /usr/bin/ditto \" & quoted form of newApp & \" \" & quoted form of targetApp & \"; then rm -rf \" & quoted form of backupApp & \" && /usr/bin/touch \" & quoted form of targetApp & \"; else rm -rf \" & quoted form of targetApp & \"; mv \" & quoted form of backupApp & \" \" & quoted form of targetApp & \"; exit 1; fi\"\n\
       do shell script installCmd with administrator privileges\n\
     end run\n"
}

#[cfg(target_os = "macos")]
fn macos_bundle_is_read_only(bundle: &Path) -> bool {
    use std::{ffi::CString, os::unix::ffi::OsStrExt as _};
    let Ok(c_path) = CString::new(bundle.as_os_str().as_bytes()) else {
        return true;
    };
    let mut stat: libc::statfs = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::statfs(c_path.as_ptr(), &mut stat) };
    if rc != 0 {
        return true;
    }
    (stat.f_flags & (libc::MNT_RDONLY as u32)) != 0
}

#[cfg(target_os = "macos")]
fn current_macos_updatable_bundle() -> Option<PathBuf> {
    static MACOS_UPDATABLE_BUNDLE: OnceLock<Option<PathBuf>> = OnceLock::new();
    if cfg!(test) {
        return None;
    }
    MACOS_UPDATABLE_BUNDLE
        .get_or_init(|| {
            let exe = std::env::current_exe().ok()?;
            let bundle = macos_app_bundle_from_exe(&exe)?;
            if macos_bundle_is_translocated(&bundle) || macos_bundle_is_read_only(&bundle) {
                return None;
            }
            Some(bundle)
        })
        .clone()
}

#[cfg(not(target_os = "macos"))]
fn current_macos_updatable_bundle() -> Option<PathBuf> {
    None
}

#[cfg(target_os = "macos")]
fn install_macos_app_bundle(bundle_path: &Path, bytes: Vec<u8>) -> Result<()> {
    use std::process::{Command, Stdio};

    if macos_bundle_is_translocated(bundle_path) || macos_bundle_is_read_only(bundle_path) {
        return Err(anyhow!(
            "Markion must be moved to a writable Applications folder before updating"
        ));
    }
    let parent = bundle_path
        .parent()
        .ok_or_else(|| anyhow!("cannot determine parent directory of Markion.app"))?;

    let (stage_dir, needs_elevation) = match tempfile::Builder::new()
        .prefix(".markion-update-stage-")
        .tempdir_in(parent)
    {
        Ok(dir) => (dir, false),
        Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => (
            tempfile::Builder::new()
                .prefix("markion-update-stage-")
                .tempdir()
                .context("creating temporary macOS update directory")?,
            true,
        ),
        Err(err) => {
            return Err(err).context("preparing macOS update staging directory");
        }
    };

    let archive_path = stage_dir.path().join("update.app.tar.gz");
    fs::write(&archive_path, &bytes).context("writing verified macOS update archive")?;
    let extract_dir = stage_dir.path().join("extracted");
    fs::create_dir(&extract_dir).context("creating macOS extraction directory")?;

    let tar_out = Command::new("/usr/bin/tar")
        .args(["-xzf"])
        .arg(&archive_path)
        .args(["-C"])
        .arg(&extract_dir)
        .stdin(Stdio::null())
        .output()
        .context("running /usr/bin/tar to extract macOS update")?;
    if !tar_out.status.success() {
        let stderr = String::from_utf8_lossy(&tar_out.stderr);
        return Err(anyhow!(
            "extracting macOS update archive failed: {}",
            stderr.trim()
        ));
    }

    let extracted_app = find_extracted_macos_app(&extract_dir)?;

    let codesign_out = Command::new("/usr/bin/codesign")
        .args(["--verify", "--deep", "--strict"])
        .arg(&extracted_app)
        .stdin(Stdio::null())
        .output()
        .context("verifying extracted macOS app code signature")?;
    if !codesign_out.status.success() {
        let stderr = String::from_utf8_lossy(&codesign_out.stderr);
        return Err(anyhow!(
            "extracted macOS app code signature verification failed: {}",
            stderr.trim()
        ));
    }

    if !needs_elevation {
        let backup_app = stage_dir.path().join("backup.app");
        match fs::rename(bundle_path, &backup_app) {
            Ok(()) => {
                if let Err(err) = fs::rename(&extracted_app, bundle_path) {
                    let _ = fs::rename(&backup_app, bundle_path);
                    return Err(err).context("installing updated Markion.app");
                }
                let _ = Command::new("/usr/bin/touch").arg(bundle_path).status();
                return Ok(());
            }
            Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {}
            Err(err) => {
                return Err(err).context("backing up current Markion.app");
            }
        }
    }

    let script_path = stage_dir.path().join("replace.applescript");
    fs::write(&script_path, macos_osascript_replace_script())
        .context("writing macOS privilege escalation helper")?;
    let backup_app = parent.join(format!(".markion-backup-{}.app", std::process::id()));
    let osa_out = Command::new("/usr/bin/osascript")
        .arg(&script_path)
        .arg(bundle_path)
        .arg(&extracted_app)
        .arg(&backup_app)
        .stdin(Stdio::null())
        .output()
        .context("requesting macOS administrator approval for update")?;
    if !osa_out.status.success() {
        let stderr = String::from_utf8_lossy(&osa_out.stderr);
        let trimmed = stderr.trim();
        if trimmed.contains("User canceled") || trimmed.contains("-128") {
            return Err(anyhow!("administrator authentication was canceled"));
        }
        return Err(anyhow!("installing updated Markion.app failed: {trimmed}"));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Linux DEB / RPM / pacman ownership detection and `pkexec` upgrade helpers
// ---------------------------------------------------------------------------

/// Parses `dpkg-query -S <path>` output (e.g. `markion: /usr/bin/markion` or
/// multiarch `markion:amd64: /usr/bin/markion`).
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn parse_dpkg_owner(stdout: &str) -> bool {
    stdout.lines().any(|line| {
        let Some((packages, _)) = line.split_once(": ") else {
            return false;
        };
        packages.split(',').any(|pkg| {
            let name = pkg.trim().split(':').next().unwrap_or("");
            name == "markion"
        })
    })
}

/// Parses exact single-package-name outputs such as `pacman -Qqo <path>` and
/// `rpm -qf --qf '%{NAME}\n' <path>`.
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn parse_exact_package_owner(stdout: &str) -> bool {
    stdout.lines().any(|line| line.trim() == "markion")
}

#[derive(Debug, Clone, Copy, Default)]
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
struct LinuxCommandTools {
    pkexec: bool,
    apt_get: bool,
    dpkg: bool,
    dnf: bool,
    zypper: bool,
    rpm: bool,
    pacman: bool,
}

impl LinuxCommandTools {
    #[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
    fn can_install(self, manager: LinuxPackageManager) -> bool {
        if !self.pkexec {
            return false;
        }
        match manager {
            LinuxPackageManager::Deb => self.apt_get || self.dpkg,
            LinuxPackageManager::Rpm => self.dnf || self.zypper || self.rpm,
            LinuxPackageManager::Pacman => self.pacman,
        }
    }
}

/// Builds the `pkexec` command line to upgrade a verified local Linux system
/// package through the host's owning package manager.
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn linux_pkexec_install_command(
    manager: LinuxPackageManager,
    package_path: &Path,
    tools: LinuxCommandTools,
) -> Result<(String, Vec<String>)> {
    if !tools.pkexec {
        return Err(anyhow!(
            "pkexec is unavailable; cannot elevate for system package upgrade"
        ));
    }
    let path = package_path
        .to_str()
        .ok_or_else(|| anyhow!("staged package path is not valid UTF-8"))?
        .to_string();
    let args = match manager {
        LinuxPackageManager::Deb => {
            if tools.apt_get {
                vec![
                    "apt-get".into(),
                    "-q".into(),
                    "-y".into(),
                    "-o".into(),
                    "Dpkg::Options::=--force-confdef".into(),
                    "-o".into(),
                    "Dpkg::Options::=--force-confold".into(),
                    "install".into(),
                    "--".into(),
                    path,
                ]
            } else if tools.dpkg {
                vec!["dpkg".into(), "-i".into(), "--".into(), path]
            } else {
                return Err(anyhow!("neither apt-get nor dpkg is available"));
            }
        }
        LinuxPackageManager::Rpm => {
            if tools.dnf {
                vec![
                    "dnf".into(),
                    "--setopt=localpkg_gpgcheck=0".into(),
                    "install".into(),
                    "-y".into(),
                    path,
                ]
            } else if tools.zypper {
                vec![
                    "zypper".into(),
                    "--non-interactive".into(),
                    "install".into(),
                    "--allow-unsigned-rpm".into(),
                    path,
                ]
            } else if tools.rpm {
                vec!["rpm".into(), "-U".into(), path]
            } else {
                return Err(anyhow!("no RPM installer (dnf, zypper, rpm) is available"));
            }
        }
        LinuxPackageManager::Pacman => {
            if tools.pacman {
                vec!["pacman".into(), "-U".into(), "--noconfirm".into(), path]
            } else {
                return Err(anyhow!("pacman is unavailable"));
            }
        }
    };
    Ok(("pkexec".into(), args))
}

#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
fn format_pkexec_failure(code: Option<i32>, stderr: &str, stdout: &str) -> anyhow::Error {
    let detail = stderr.trim();
    let detail = if detail.is_empty() {
        stdout.trim()
    } else {
        detail
    };
    let last_line = detail
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    match code {
        Some(126) => anyhow!("administrator authentication was canceled"),
        Some(127) => {
            if last_line.is_empty() {
                anyhow!("administrator authorization is unavailable (pkexec exit 127)")
            } else {
                anyhow!("administrator authorization is unavailable (pkexec exit 127): {last_line}")
            }
        }
        Some(other) => {
            if last_line.is_empty() {
                anyhow!("system package installation failed (exit {other})")
            } else {
                anyhow!("system package installation failed (exit {other}): {last_line}")
            }
        }
        None => anyhow!("system package installation terminated unexpectedly"),
    }
}

#[cfg(target_os = "linux")]
fn command_exists(name: &str) -> bool {
    use std::os::unix::fs::PermissionsExt as _;
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|dir| {
        let candidate = dir.join(name);
        fs::metadata(&candidate)
            .is_ok_and(|meta| meta.is_file() && (meta.permissions().mode() & 0o111 != 0))
    })
}

#[cfg(target_os = "linux")]
fn current_linux_command_tools() -> LinuxCommandTools {
    LinuxCommandTools {
        pkexec: command_exists("pkexec"),
        apt_get: command_exists("apt-get"),
        dpkg: command_exists("dpkg"),
        dnf: command_exists("dnf"),
        zypper: command_exists("zypper"),
        rpm: command_exists("rpm"),
        pacman: command_exists("pacman"),
    }
}

#[cfg(target_os = "linux")]
fn query_package_owner(program: &str, args: &[&str], exe: &Path) -> Option<String> {
    use std::process::{Command, Stdio};
    let output = Command::new(program)
        .args(args)
        .arg(exe)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(target_os = "linux")]
fn detect_linux_system_install() -> Option<LinuxSystemInstall> {
    static LINUX_SYSTEM_INSTALL: OnceLock<Option<LinuxSystemInstall>> = OnceLock::new();
    if cfg!(test) || running_as_appimage() {
        return None;
    }
    *LINUX_SYSTEM_INSTALL.get_or_init(|| {
        let exe = std::env::current_exe().ok()?;
        // Only probe system package managers for binaries installed under /usr/.
        // Local dev builds, cargo targets, and extracted archives never spawn queries.
        if !exe.starts_with("/usr/") {
            return None;
        }
        let tools = current_linux_command_tools();
        let probe_order: [LinuxPackageManager; 3] = if exe == Path::new("/usr/lib/markion/markion")
        {
            [
                LinuxPackageManager::Pacman,
                LinuxPackageManager::Deb,
                LinuxPackageManager::Rpm,
            ]
        } else {
            [
                LinuxPackageManager::Deb,
                LinuxPackageManager::Rpm,
                LinuxPackageManager::Pacman,
            ]
        };
        for manager in probe_order {
            let owned = match manager {
                LinuxPackageManager::Pacman => {
                    tools.pacman
                        && query_package_owner("pacman", &["-Qqo"], &exe)
                            .is_some_and(|out| parse_exact_package_owner(&out))
                }
                LinuxPackageManager::Deb => {
                    command_exists("dpkg-query")
                        && query_package_owner("dpkg-query", &["-S"], &exe)
                            .is_some_and(|out| parse_dpkg_owner(&out))
                }
                LinuxPackageManager::Rpm => {
                    tools.rpm
                        && query_package_owner("rpm", &["-qf", "--qf", "%{NAME}\n"], &exe)
                            .is_some_and(|out| parse_exact_package_owner(&out))
                }
            };
            if owned {
                return Some(LinuxSystemInstall {
                    manager,
                    pkexec_ready: tools.can_install(manager),
                });
            }
        }
        None
    })
}

#[cfg(not(target_os = "linux"))]
fn detect_linux_system_install() -> Option<LinuxSystemInstall> {
    None
}

#[cfg(target_os = "linux")]
fn install_linux_system_package(manager: LinuxPackageManager, bytes: Vec<u8>) -> Result<()> {
    use std::{
        os::unix::fs::PermissionsExt as _,
        process::{Command, Stdio},
    };

    // Place the verified package in a user-owned, world-readable temp dir under
    // /tmp so privilege-dropping package managers (such as APT's `_apt` user)
    // can read the local package while only the user and root can write to it.
    let stage_dir = tempfile::Builder::new()
        .prefix("markion-pkg-update-")
        .tempdir_in("/tmp")
        .or_else(|_| {
            tempfile::Builder::new()
                .prefix("markion-pkg-update-")
                .tempdir()
        })
        .context("creating temporary directory for Linux package upgrade")?;
    fs::set_permissions(stage_dir.path(), fs::Permissions::from_mode(0o755))
        .context("setting staging directory permissions")?;

    let package_path = stage_dir.path().join(manager.staging_filename());
    fs::write(&package_path, &bytes).context("writing verified Linux update package")?;
    fs::set_permissions(&package_path, fs::Permissions::from_mode(0o644))
        .context("setting staged package permissions")?;

    let tools = current_linux_command_tools();
    let (program, args) = linux_pkexec_install_command(manager, &package_path, tools)?;
    let output = Command::new(&program)
        .args(&args)
        .stdin(Stdio::null())
        .output()
        .context("invoking pkexec for system package upgrade")?;

    if output.status.success() {
        Ok(())
    } else {
        Err(format_pkexec_failure(
            output.status.code(),
            &String::from_utf8_lossy(&output.stderr),
            &String::from_utf8_lossy(&output.stdout),
        ))
    }
}

#[cfg(target_os = "linux")]
fn relaunch_linux_system_package() -> bool {
    use std::process::{Command, Stdio};
    // Prefer `/usr/bin/markion` so Arch/Omarchy retains its Lavapipe recovery
    // launcher rather than bypassing it via `/usr/lib/markion/markion`.
    let launcher = Path::new("/usr/bin/markion");
    let target = if launcher.is_file() {
        launcher.to_path_buf()
    } else if let Ok(exe) = std::env::current_exe() {
        exe
    } else {
        return false;
    };
    Command::new(target).stdin(Stdio::null()).spawn().is_ok()
}

/// Fetches and parses GitHub's latest published release. Runs on the shared
/// HTTP runtime (`network::fetch_url_bytes`), so no new tokio runtime is
/// created and no GPUI `HttpClient` registration is needed.
fn fetch_latest_release(url: &str) -> Result<GitHubRelease> {
    let bytes = network::fetch_url_bytes(url)?;
    serde_json::from_slice(&bytes)
        .with_context(|| format!("parsing GitHub latest release response from {url}"))
}

/// Compares the release tag against the running build's version and, if newer,
/// maps the user's platform to the matching GitHub asset URL.
fn compare_with_running(release: &GitHubRelease) -> UpdateCheckOutcome {
    compare_with_running_with_package(
        release,
        consts::OS,
        consts::ARCH,
        running_as_appimage(),
        detect_linux_system_install().map(|install| install.manager),
    )
}

#[cfg(test)]
fn compare_with_running_for(
    release: &GitHubRelease,
    os: &str,
    arch: &str,
    appimage: bool,
) -> UpdateCheckOutcome {
    compare_with_running_with_package(release, os, arch, appimage, None)
}

fn compare_with_running_with_package(
    release: &GitHubRelease,
    os: &str,
    arch: &str,
    appimage: bool,
    linux_package: Option<LinuxPackageManager>,
) -> UpdateCheckOutcome {
    let Some(version) = release.tag_name.strip_prefix('v') else {
        return UpdateCheckOutcome::Failed {
            error: format!(
                "GitHub release tag {:?} does not start with 'v'",
                release.tag_name
            ),
            manual_url: release.html_url.clone(),
        };
    };
    let Some(remote) = parse_semver(version) else {
        return UpdateCheckOutcome::Failed {
            error: format!(
                "GitHub release tag {:?} is not a valid release version",
                release.tag_name
            ),
            manual_url: release.html_url.clone(),
        };
    };
    let Some(current) = parse_semver(env!("CARGO_PKG_VERSION")) else {
        return UpdateCheckOutcome::Failed {
            error: format!(
                "running version {:?} is not a valid semver",
                env!("CARGO_PKG_VERSION")
            ),
            manual_url: release.html_url.clone(),
        };
    };
    if remote <= current {
        return UpdateCheckOutcome::UpToDate;
    }
    let url = match browser_download_url_for_package(release, os, arch, appimage, linux_package) {
        Ok(url) => url,
        Err(error) => {
            return UpdateCheckOutcome::Failed {
                error,
                manual_url: release.html_url.clone(),
            };
        }
    };
    UpdateCheckOutcome::Available {
        version: version.to_string(),
        url,
    }
}

/// Returns the exact supported package URL, or the Release page on an
/// unsupported OS/architecture where no installable package can be promised.
#[cfg(test)]
fn browser_download_url(
    release: &GitHubRelease,
    os: &str,
    arch: &str,
    appimage: bool,
) -> Result<String, String> {
    browser_download_url_for_package(release, os, arch, appimage, None)
}

fn browser_download_url_for_package(
    release: &GitHubRelease,
    os: &str,
    arch: &str,
    appimage: bool,
    linux_package: Option<LinuxPackageManager>,
) -> Result<String, String> {
    browser_download_url_with_os_release_and_package(
        release,
        os,
        arch,
        appimage,
        linux_package,
        read_os_release().as_deref(),
    )
}

/// Like [`browser_download_url`], with the `/etc/os-release` contents supplied
/// by the caller so tests stay hermetic.
#[cfg(test)]
fn browser_download_url_with_os_release(
    release: &GitHubRelease,
    os: &str,
    arch: &str,
    appimage: bool,
    os_release: Option<&str>,
) -> Result<String, String> {
    browser_download_url_with_os_release_and_package(release, os, arch, appimage, None, os_release)
}

fn browser_download_url_with_os_release_and_package(
    release: &GitHubRelease,
    os: &str,
    arch: &str,
    appimage: bool,
    linux_package: Option<LinuxPackageManager>,
    os_release: Option<&str>,
) -> Result<String, String> {
    let asset_suffix = match (os, arch) {
        ("windows", "x86_64") => "_x64-setup.exe",
        ("macos", "aarch64") => "_aarch64.dmg",
        ("macos", "x86_64") => "_x64.dmg",
        // An AppImage install offers the AppImage on any distro — the user
        // picked that package type and the signed updater replaces it.
        ("linux", "x86_64") if appimage => "_x86_64.AppImage",
        ("linux", "aarch64") if appimage => "_aarch64.AppImage",
        ("linux", _) => {
            let manager = linux_package.unwrap_or_else(|| {
                if linux_is_arch_family(os_release) {
                    LinuxPackageManager::Pacman
                } else {
                    LinuxPackageManager::Deb
                }
            });
            let Some((_, suffix)) = manager.release_asset(arch) else {
                return Ok(release.html_url.clone());
            };
            suffix
        }
        _ => return Ok(release.html_url.clone()),
    };
    release
        .assets
        .iter()
        .find(|asset| asset.name.ends_with(asset_suffix))
        .map(|asset| asset.browser_download_url.clone())
        .ok_or_else(|| format!("latest GitHub Release has no asset ending with {asset_suffix:?}"))
}

/// Arch-based distributions identify themselves with `ID=arch` or an
/// `arch` token in the space-separated `ID_LIKE` list in `/etc/os-release`.
fn linux_is_arch_family(os_release: Option<&str>) -> bool {
    let Some(text) = os_release else {
        return false;
    };
    let mut id_is_arch = false;
    let mut id_like_arch = false;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_matches('"');
        match key.trim() {
            "ID" => id_is_arch = value == "arch",
            "ID_LIKE" => id_like_arch = value.split_whitespace().any(|token| token == "arch"),
            _ => {}
        }
    }
    id_is_arch || id_like_arch
}

/// Reads `/etc/os-release` for the update-check asset mapping. The file only
/// exists on Linux, so other platforms — and any read failure — yield `None`
/// and keep the default asset choice.
fn read_os_release() -> Option<String> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    std::fs::read_to_string("/etc/os-release").ok()
}

/// Minimal `MAJOR.MINOR.PATCH` parser. Markion tags are strict `vX.Y.Z`, so
/// pre-release/build metadata is intentionally unsupported; if pre-release
/// tags are introduced later, swap this for the `semver` crate.
fn parse_semver(text: &str) -> Option<(u64, u64, u64)> {
    let mut parts = text.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Modifiers;

    #[test]
    fn automatic_update_interval_handles_boundaries_and_invalid_clocks() {
        use time::{OffsetDateTime, format_description::well_known::Rfc3339};
        let now = OffsetDateTime::parse("2026-11-17T12:00:00Z", &Rfc3339).unwrap();
        for last in [
            None,
            Some("invalid"),
            Some("2026-11-17T12:00:01Z"),
            Some("2026-11-17T07:00:00Z"),
        ] {
            assert!(update_check_due(last, now), "should check for {last:?}");
        }
        for last in [
            "2026-11-17T07:00:01Z",
            "2026-11-17T12:00:00Z",
            "2026-11-17T15:00:01+08:00",
        ] {
            assert!(!update_check_due(Some(last), now), "should wait for {last}");
        }
    }

    #[test]
    fn manifest_must_match_the_discovered_release() {
        assert!(ensure_update_version("9.9.9", "9.9.9").is_ok());
        for actual in ["9.9.8", "10.0.0", "bad", "9.9.9-beta.1"] {
            assert!(ensure_update_version("9.9.9", actual).is_err());
        }
        assert!(ensure_update_version("bad", "bad").is_err());
    }

    #[test]
    fn legacy_startup_override_bypasses_time_but_never_active_operations() {
        let now = time::OffsetDateTime::now_utc();
        let recent = now
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap();
        let mut state = UpdateState::default();
        assert!(!state.should_check(Some(&recent), now, false));
        assert!(state.should_check(Some(&recent), now, true));
        state.busy = true;
        assert!(!state.should_check(None, now, true));
        state.busy = false;
        state.prompt_open = true;
        assert!(!state.should_check(None, now, true));
    }

    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    fn staged_fixture() -> ReadyUpdate {
        use sha2::{Digest, Sha256};
        use std::io::Write;
        let bytes = b"offline authenticated-package stand-in; never execute";
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(bytes).unwrap();
        let digest = Sha256::digest(bytes).into();
        let temp_path = file.into_temp_path();
        #[cfg(any(windows, target_os = "linux"))]
        let package = {
            use cargo_packager_updater::{Config, Update, UpdateFormat, url::Url};
            PreparedUpdate::Packager {
                file: temp_path,
                digest,
                metadata: Update {
                    config: Config {
                        endpoints: vec![],
                        pubkey: String::new(),
                        windows: None,
                    },
                    body: None,
                    current_version: env!("CARGO_PKG_VERSION").into(),
                    version: "9.9.9".into(),
                    date: None,
                    target: "fixture".into(),
                    extract_path: PathBuf::new(),
                    download_url: Url::parse(GITHUB_LATEST_RELEASE_URL).unwrap(),
                    signature: String::new(),
                    timeout: None,
                    headers: Default::default(),
                    format: if cfg!(windows) {
                        UpdateFormat::Nsis
                    } else {
                        UpdateFormat::AppImage
                    },
                },
            }
        };
        #[cfg(target_os = "macos")]
        let package = PreparedUpdate::MacOsApp {
            bundle_path: PathBuf::from("/Applications/Markion.app"),
            file: temp_path,
            digest,
        };
        ReadyUpdate {
            version: "9.9.9".into(),
            manual_url: GITHUB_LATEST_RELEASE_URL.into(),
            package,
        }
    }

    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    fn staged_fixture_path(package: &PreparedUpdate) -> PathBuf {
        match package {
            #[cfg(any(windows, target_os = "linux"))]
            PreparedUpdate::Packager { file, .. } => file.to_path_buf(),
            #[cfg(target_os = "linux")]
            PreparedUpdate::LinuxSystem { file, .. } => file.to_path_buf(),
            #[cfg(target_os = "macos")]
            PreparedUpdate::MacOsApp { file, .. } => file.to_path_buf(),
        }
    }

    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    #[test]
    fn staged_update_rejects_tampering_and_cleans_up() {
        let ready = staged_fixture();
        let path = staged_fixture_path(&ready.package);
        assert!(read_verified_package(&ready.package).is_ok());
        fs::write(&path, b"modified after authentication").unwrap();
        assert!(read_verified_package(&ready.package).is_err());
        drop(ready);
        assert!(!path.exists());
    }

    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    #[test]
    fn active_operations_and_ready_payloads_prevent_duplicate_checks() {
        let mut state = UpdateState::default();
        assert!(state.can_check());
        state.busy = true;
        assert!(!state.can_check());
        state.busy = false;
        state.prompt_open = true;
        assert!(!state.can_check());
        state.prompt_open = false;
        state.installing = true;
        assert!(!state.can_check());
        state.installing = false;
        state.ready = Some(Arc::new(staged_fixture()));
        assert!(!state.can_check());
    }

    #[gpui::test]
    fn automatic_update_preference_persists_without_changing_documents(
        cx: &mut gpui::TestAppContext,
    ) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.toml");
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |app, cx| {
            app.preferences_path = path.clone();
            app.automatically_download_updates = true;
            let version = app.active_tab().document.version();
            let preview = app.active_tab().document.preview_blocks_shared();
            let dirty = app.active_tab().is_dirty();
            app.toggle_automatic_update_downloads(cx);
            assert!(!app.automatically_download_updates);
            assert!(!app.current_preferences().automatically_download_updates);
            assert_eq!(app.active_tab().document.version(), version);
            assert_eq!(app.active_tab().is_dirty(), dirty);
            assert!(Arc::ptr_eq(
                &preview,
                &app.active_tab().document.preview_blocks_shared()
            ));
        });
        assert!(
            !load_app_preferences(&path)
                .unwrap()
                .automatically_download_updates
        );
        cx.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.reset_preferences(&ResetPreferences, window, cx);
            })
        });
        let label = app.update(cx, |app, _| app.tr(Msg::DialogButtonReset).to_string());
        cx.simulate_prompt_answer(&label);
        cx.run_until_parked();
        app.update(cx, |app, _| assert!(app.automatically_download_updates));
        assert!(
            load_app_preferences(&path)
                .unwrap()
                .automatically_download_updates
        );
    }

    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    #[gpui::test]
    fn ready_update_survives_later_and_dirty_restart_rejection(cx: &mut gpui::TestAppContext) {
        let ready = Arc::new(staged_fixture());
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |app, _| app.update_state.ready = Some(ready.clone()));
        cx.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.check_for_updates(&CheckForUpdates, window, cx);
            })
        });
        cx.run_until_parked();
        let later = cx.debug_bounds("update-dialog-later").unwrap();
        cx.simulate_click(later.center(), Modifiers::none());
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert!(Arc::ptr_eq(
                app.update_state.ready.as_ref().unwrap(),
                &ready
            ));
            assert!(!app.update_state.busy);
            assert!(!app.update_state.prompt_open);
        });
        cx.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.check_for_updates(&CheckForUpdates, window, cx);
            })
        });
        cx.run_until_parked();
        app.update(cx, |app, _| {
            app.active_tab_mut().document.insert(0, "unsaved");
        });
        let restart = cx.debug_bounds("update-dialog-restart").unwrap();
        cx.simulate_click(restart.center(), Modifiers::none());
        cx.run_until_parked();
        assert!(cx.debug_bounds("update-dialog-ok").is_some());
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert!(app.active_tab().is_dirty());
            assert!(Arc::ptr_eq(
                app.update_state.ready.as_ref().unwrap(),
                &ready
            ));
            assert!(!app.update_state.busy);
            assert!(!app.update_state.prompt_open);
            assert!(!app.update_state.installing);
            assert!(read_verified_package(&ready.package).is_ok());
        });
    }

    #[gpui::test]
    fn update_dialog_uses_active_theme_and_restores_focus(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        for theme in ["One Light", "One Dark"] {
            let (focus, palette) = cx.update(|window, cx| {
                app.update(cx, |app, cx| {
                    app.set_theme_selection(theme);
                    let focus = app.focus_handle.clone();
                    window.focus(&focus, cx);
                    app.show_update_up_to_date(window.window_handle(), cx);
                    (focus, app.palette())
                })
            });
            cx.run_until_parked();
            assert_eq!(
                cx.debug_quad_colors("update-dialog"),
                Some((palette.panel_bg.into(), palette.border.into())),
                "{theme}"
            );
            assert_eq!(
                cx.debug_quad_colors("update-dialog-ok"),
                Some((
                    palette.control_hover_bg.into(),
                    palette.control_hover_text.into()
                )),
                "{theme}"
            );
            assert!(cx.update(|window, _| !focus.is_focused(window)));
            if theme == "One Dark" {
                let ok = cx.debug_bounds("update-dialog-ok").unwrap();
                cx.simulate_click(ok.center(), Modifiers::none());
            } else {
                cx.simulate_keystrokes("escape");
            }
            cx.run_until_parked();
            assert!(cx.update(|window, _| {
                window.prompt_dismissal().is_none() && focus.is_focused(window)
            }));
            app.read_with(cx, |app, _| assert!(!app.update_state.prompt_open));
        }
    }

    #[gpui::test]
    fn update_dialog_wraps_and_scrolls_long_details_in_a_narrow_window(
        cx: &mut gpui::TestAppContext,
    ) {
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        cx.simulate_resize(size(px(320.), px(260.)));
        cx.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.language = Language::De;
                let error = "An unusually long update error with a long path: ".to_owned()
                    + &"detail/".repeat(200);
                app.show_update_check_failure(
                    error,
                    GITHUB_LATEST_RELEASE_URL.to_owned(),
                    window.window_handle(),
                    cx,
                );
            });
        });
        cx.run_until_parked();
        let dialog = cx.debug_bounds("update-dialog").unwrap();
        let details_viewport = cx.debug_bounds("themed-dialog-detail-scroll").unwrap();
        let details = cx.debug_bounds("themed-dialog-detail").unwrap();
        let later = cx.debug_bounds("update-dialog-later").unwrap();
        let primary = cx.debug_bounds("update-dialog-download").unwrap();
        assert!(dialog.left() >= px(0.) && dialog.right() <= px(320.));
        assert!(dialog.top() >= px(0.) && dialog.bottom() <= px(260.));
        assert!(details.size.width <= details_viewport.size.width);
        assert!(details_viewport.size.height > px(0.));
        assert!(details.size.height > details_viewport.size.height);
        for action in [primary, later] {
            assert!(action.left() >= dialog.left() && action.right() <= dialog.right());
            assert!(
                action.top() >= details_viewport.bottom() && action.bottom() <= dialog.bottom()
            );
        }

        cx.simulate_keystrokes("pagedown");
        cx.run_until_parked();
        let scrolled = cx.debug_bounds("themed-dialog-detail").unwrap();
        assert!(scrolled.top() < details.top());
        assert_eq!(cx.debug_bounds("update-dialog-later"), Some(later));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(cx.update(|window, _| window.prompt_dismissal().is_none()));
        app.read_with(cx, |app, _| assert!(!app.update_state.prompt_open));
    }

    #[gpui::test]
    fn update_dialog_waits_for_unsaved_changes_confirmation(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        let focus = app.read_with(cx, |app, _| app.focus_handle.clone());
        cx.update(|window, cx| {
            window.focus(&focus, cx);
            app.update(cx, |app, cx| {
                app.active_tab_mut().document.insert(0, "unsaved");
                app.request_window_close(window, cx);
                app.show_update_up_to_date(window.window_handle(), cx);
            });
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("unsaved-changes-dialog").is_some());
        assert!(cx.debug_bounds("update-dialog").is_none());
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(cx.debug_quad_colors("update-dialog").is_some());
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        app.read_with(cx, |app, _| {
            assert!(app.active_tab().is_dirty());
            assert!(!app.update_state.prompt_open);
        });
        assert!(cx.update(|window, _| focus.is_focused(window)));
    }

    #[gpui::test]
    fn unsaved_changes_can_replace_update_dialog_and_restore_editor_focus(
        cx: &mut gpui::TestAppContext,
    ) {
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        let focus = app.read_with(cx, |app, _| app.focus_handle.clone());
        cx.update(|window, cx| {
            window.focus(&focus, cx);
            app.update(cx, |app, cx| {
                app.active_tab_mut().document.insert(0, "unsaved");
                app.show_update_up_to_date(window.window_handle(), cx);
            });
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("update-dialog").is_some());
        cx.update(|window, cx| {
            app.update(cx, |app, cx| app.request_window_close(window, cx));
        });
        cx.run_until_parked();
        assert!(cx.debug_quad_colors("unsaved-changes-dialog").is_some());
        app.read_with(cx, |app, _| {
            assert!(app.confirming_close);
            assert!(!app.update_state.prompt_open);
        });
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(cx.update(|window, _| focus.is_focused(window)));
        app.read_with(cx, |app, _| {
            assert!(app.active_tab().is_dirty());
            assert!(!app.update_state.prompt_open);
        });
    }

    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    #[gpui::test]
    fn edits_during_staged_read_block_installation(cx: &mut gpui::TestAppContext) {
        let (app, cx) = cx.add_window_view(|_, cx| MarkionApp::new(cx));
        app.update(cx, |app, _| {
            app.tabs = vec![EditorTab::new(MarkdownDocument::from_text("clean"))];
            app.update_state.ready = Some(Arc::new(staged_fixture()));
        });
        cx.update(|window, cx| {
            app.update(cx, |app, cx| {
                app.install_ready_update(window.window_handle(), cx);
                assert!(app.update_state.busy);
                app.active_tab_mut()
                    .document
                    .insert(0, "typed during validation ");
            });
        });
        cx.run_until_parked();
        app.update(cx, |app, _| {
            assert!(!app.update_state.busy);
            assert!(!app.update_state.installing);
            assert!(app.update_state.ready.is_some());
            assert!(
                app.active_tab()
                    .document
                    .text()
                    .starts_with("typed during validation")
            );
        });
    }

    #[test]
    fn automatic_update_messages_are_localized_and_substitute_versions() {
        for language in Language::all() {
            for message in [
                Msg::PrefPanelUpdatesSection,
                Msg::PrefPanelAutomaticUpdateDownloads,
                Msg::PrefPanelUpdateCheckHint,
                Msg::PrefPanelManualUpdateHint,
                Msg::StatusUpdateInstalling,
                Msg::DialogUpdateReadyTitle,
                Msg::DialogButtonRestartAndUpdate,
            ] {
                assert!(!t(*language, message).trim().is_empty());
            }
            for message in [Msg::StatusUpdateReady, Msg::DialogUpdateReadyDetail] {
                let text = tf(*language, message, &["9.9.9"]);
                assert!(text.contains("9.9.9"));
                assert!(!text.contains("{0}"));
            }
        }
    }

    fn release_with_version(version: &str) -> GitHubRelease {
        GitHubRelease {
            tag_name: format!("v{version}"),
            html_url: format!("https://github.com/willmove/markion/releases/tag/v{version}"),
            assets: [
                ("markion_9.9.9_x64-setup.exe", "windows"),
                ("Markion_9.9.9_aarch64.dmg", "macos"),
                ("Markion_9.9.9_x64.dmg", "macos-x64"),
                ("markion_9.9.9_amd64.deb", "linux"),
                ("markion_9.9.9_x86_64.rpm", "rpm"),
                ("markion_9.9.9_x86_64.AppImage", "appimage"),
                ("markion_9.9.9_arm64.deb", "arm-deb"),
                ("markion_9.9.9_aarch64.rpm", "arm-rpm"),
                ("markion_9.9.9_aarch64.AppImage", "arm-appimage"),
                ("markion-9.9.9-1-x86_64.pkg.tar.zst", "arch"),
            ]
            .into_iter()
            .map(|(name, platform)| GitHubReleaseAsset {
                name: name.to_string(),
                browser_download_url: format!(
                    "https://github.com/willmove/markion/releases/download/v{version}/{platform}"
                ),
            })
            .collect(),
        }
    }

    #[test]
    fn semver_parser_handles_releases() {
        assert_eq!(parse_semver("0.1.12"), Some((0, 1, 12)));
        assert_eq!(parse_semver("1.0.0"), Some((1, 0, 0)));
        assert_eq!(parse_semver("0.0.0"), Some((0, 0, 0)));
        assert_eq!(parse_semver("0.1"), None);
        assert_eq!(parse_semver("0.1.12.3"), None);
        assert_eq!(parse_semver("0.1.x"), None);
        assert_eq!(parse_semver(""), None);
    }

    #[test]
    fn signed_install_requires_a_self_updatable_package_and_a_public_key() {
        let key = Some("encoded-public-key");
        let appimage = Some("/opt/Markion.AppImage");
        let env = |os: &'static str,
                   arch: &'static str,
                   public_key: Option<&'static str>,
                   appimage: Option<&'static str>,
                   linux_package: Option<LinuxPackageManager>,
                   macos_updatable_bundle: bool| {
            UpdateEnvironment {
                os,
                arch,
                public_key,
                appimage,
                linux_package,
                macos_updatable_bundle,
            }
        };

        assert_eq!(
            signed_update_kind_for(env("windows", "x86_64", key, None, None, false)),
            Some(SignedUpdateKind::WindowsNsis)
        );
        assert_eq!(
            update_primary_action_for_env(env("windows", "x86_64", None, None, None, false)),
            UpdatePrimaryAction::BrowserDownload
        );
        assert_eq!(
            update_primary_action_for_env(env("windows", "x86_64", Some("   "), None, None, false)),
            UpdatePrimaryAction::BrowserDownload
        );
        assert_eq!(
            update_primary_action_for_env(env("windows", "aarch64", key, None, None, false)),
            UpdatePrimaryAction::BrowserDownload
        );

        assert_eq!(
            signed_update_kind_for(env(
                "linux",
                "x86_64",
                key,
                appimage,
                Some(LinuxPackageManager::Deb),
                false
            )),
            Some(SignedUpdateKind::LinuxAppImage),
            "AppImage launch must take precedence over system package managers"
        );
        for manager in [
            LinuxPackageManager::Deb,
            LinuxPackageManager::Rpm,
            LinuxPackageManager::Pacman,
        ] {
            assert_eq!(
                signed_update_kind_for(env("linux", "x86_64", key, None, Some(manager), false)),
                Some(SignedUpdateKind::LinuxSystemPackage(manager))
            );
            assert_eq!(
                update_primary_action_for_env(env(
                    "linux",
                    "x86_64",
                    None,
                    None,
                    Some(manager),
                    false
                )),
                UpdatePrimaryAction::BrowserDownload,
                "keyless Linux system-package builds must keep browser fallback"
            );
        }
        assert_eq!(
            update_primary_action_for_env(env("linux", "x86_64", key, None, None, false)),
            UpdatePrimaryAction::BrowserDownload,
            "unowned Linux launches without APPIMAGE or pkexec-ready package keep browser fallback"
        );
        assert_eq!(
            update_primary_action_for_env(env("linux", "x86_64", key, Some("   "), None, false)),
            UpdatePrimaryAction::BrowserDownload
        );
        assert_eq!(
            update_primary_action_for_env(env("linux", "x86_64", None, appimage, None, false)),
            UpdatePrimaryAction::BrowserDownload,
            "untagged/local builds embed no key"
        );

        for manager in [LinuxPackageManager::Deb, LinuxPackageManager::Rpm] {
            let mut linux = env("linux", "aarch64", key, None, Some(manager), false);
            assert_eq!(
                signed_update_kind_for(linux),
                Some(SignedUpdateKind::LinuxSystemPackage(manager))
            );
            linux.appimage = appimage;
            assert_eq!(
                signed_update_kind_for(linux),
                Some(SignedUpdateKind::LinuxAppImage)
            );
            linux.public_key = None;
            assert_eq!(signed_update_kind_for(linux), None);
            linux.appimage = None;
            assert_eq!(signed_update_kind_for(linux), None);
        }
        assert_eq!(
            signed_update_kind_for(env(
                "linux",
                "aarch64",
                key,
                None,
                Some(LinuxPackageManager::Pacman),
                false
            )),
            None
        );
        for arch in ["aarch64", "x86_64"] {
            assert_eq!(
                signed_update_kind_for(env("macos", arch, key, None, None, true)),
                Some(SignedUpdateKind::MacOsAppBundle)
            );
            assert_eq!(
                update_primary_action_for_env(env("macos", arch, key, None, None, false)),
                UpdatePrimaryAction::BrowserDownload,
                "macOS launches outside an updatable .app bundle must keep browser fallback"
            );
            assert_eq!(
                update_primary_action_for_env(env("macos", arch, None, None, None, true)),
                UpdatePrimaryAction::BrowserDownload,
                "keyless macOS builds must keep browser fallback"
            );
        }
    }

    #[test]
    fn update_available_detail_never_contains_the_raw_download_url() {
        for language in [
            Language::En,
            Language::ZhHans,
            Language::ZhHant,
            Language::Ja,
            Language::Fr,
            Language::De,
            Language::Es,
            Language::Ko,
        ] {
            let detail = tf(language, Msg::DialogUpdateAvailableDetail, &["9.9.9"]);
            assert!(detail.contains("9.9.9"), "missing version in {language:?}");
            assert!(!detail.contains("http"), "raw URL leaked in {language:?}");
        }
    }

    #[test]
    fn updater_flow_preserves_manual_and_dirty_document_fallbacks() {
        let source = include_str!("update.rs");
        assert!(source.contains("EditorTab::is_dirty"));
        assert!(source.contains("background_executor()"));
        assert!(source.contains("catch_unwind"));
        assert!(source.contains("Msg::DialogButtonDownloadManually"));
        assert!(
            source.contains("std::env::var(\"APPIMAGE\")"),
            "the AppImage launch signal gates the Linux AppImage signed-install path"
        );
        assert!(
            source.contains("finish_signed_update"),
            "a successful install must relaunch-and-quit or defer to the installer"
        );
        assert!(
            source.contains("\"pkexec\""),
            "Linux system-package updates must elevate through PolicyKit pkexec"
        );
        assert!(
            source.contains("/usr/bin/codesign"),
            "macOS bundle updates must verify codesign before replacing Markion.app"
        );
        let endpoints = signed_update_manifest_endpoints();
        assert!(endpoints[0].ends_with("/markion-releases/latest/update.json"));
        assert!(endpoints[1].ends_with("/latest/download/update.json"));
    }

    fn test_minisign_vectors() -> (String, String, &'static [u8]) {
        use base64::Engine as _;
        let pub_key_raw = "untrusted comment: minisign public key E7620F1842B4E81F\n\
RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
        let sig_raw = "untrusted comment: signature from minisign secret key\n\
RUQf6LRCGA9i559r3g7V1qNyJDApGip8MfqcadIgT9CuhV3EMhHoN1mGTkUidF/z7SrlQgXdy8ofjb7bNJJylDOocrCo8KLzZwo=\n\
trusted comment: timestamp:1556193335\tfile:test\n\
y/rUw2y8/hOUYjZU71eHp/Wo1KZ40fGy2VJEDl34XMJM+TX48Ss/17u3IvIfbVR1FkZZSNCisQbuQY+bHwhEBg==";
        let pub_key_b64 = base64::engine::general_purpose::STANDARD.encode(pub_key_raw);
        let sig_b64 = base64::engine::general_purpose::STANDARD.encode(sig_raw);
        (pub_key_b64, sig_b64, b"test")
    }

    #[test]
    fn minisign_signature_verification_accepts_valid_and_rejects_tampering() {
        let (pub_key_b64, sig_b64, payload) = test_minisign_vectors();
        verify_minisign_signature(payload, &sig_b64, &pub_key_b64).unwrap();
        assert!(
            verify_minisign_signature(b"Test", &sig_b64, &pub_key_b64).is_err(),
            "a 1-byte tampered payload must be rejected"
        );
        assert!(
            verify_minisign_signature(payload, "not-valid-base64!!!", &pub_key_b64).is_err(),
            "malformed signatures must be rejected"
        );
        assert!(
            verify_minisign_signature(payload, &sig_b64, "not-valid-base64!!!").is_err(),
            "malformed public keys must be rejected"
        );
    }

    #[test]
    fn extended_update_manifest_parses_and_stays_backwards_compatible() {
        let (_, sig_b64, _) = test_minisign_vectors();
        let json = format!(
            r#"{{
              "version": "9.9.9",
              "notes": "Markion 9.9.9",
              "pub_date": "2026-11-28T10:00:00Z",
              "platforms": {{
                "windows-x86_64": {{
                  "url": "https://example.com/markion_9.9.9_x64-setup.exe",
                  "signature": "{sig_b64}",
                  "format": "nsis"
                }},
                "linux-x86_64": {{
                  "url": "https://example.com/markion_9.9.9_x86_64.AppImage",
                  "signature": "{sig_b64}",
                  "format": "appimage"
                }},
                "linux-aarch64": {{
                  "url": "https://example.com/markion_9.9.9_aarch64.AppImage",
                  "signature": "{sig_b64}",
                  "format": "appimage"
                }},
                "macos-aarch64": {{
                  "url": "https://example.com/Markion_9.9.9_aarch64.app.tar.gz",
                  "signature": "{sig_b64}",
                  "format": "app"
                }},
                "macos-x86_64": {{
                  "url": "https://example.com/Markion_9.9.9_x64.app.tar.gz",
                  "signature": "{sig_b64}",
                  "format": "app"
                }}
              }},
              "system_packages": {{
                "linux-x86_64-deb": {{
                  "url": "https://example.com/markion_9.9.9_amd64.deb",
                  "signature": "{sig_b64}",
                  "format": "deb"
                }},
                "linux-x86_64-rpm": {{
                  "url": "https://example.com/markion_9.9.9_x86_64.rpm",
                  "signature": "{sig_b64}",
                  "format": "rpm"
                }},
                "linux-aarch64-deb": {{
                  "url": "https://example.com/markion_9.9.9_arm64.deb",
                  "signature": "{sig_b64}",
                  "format": "deb"
                }},
                "linux-aarch64-rpm": {{
                  "url": "https://example.com/markion_9.9.9_aarch64.rpm",
                  "signature": "{sig_b64}",
                  "format": "rpm"
                }},
                "linux-x86_64-pacman": {{
                  "url": "https://example.com/markion-9.9.9-1-x86_64.pkg.tar.zst",
                  "signature": "{sig_b64}",
                  "format": "pacman"
                }}
              }}
            }}"#
        );

        let manifest: SignedUpdateManifest = serde_json::from_str(&json).unwrap();
        assert_eq!(manifest.version, "9.9.9");
        assert!(
            select_manifest_entry(
                &manifest,
                ManifestSection::Platforms,
                "macos-aarch64",
                "app"
            )
            .is_ok()
        );
        assert!(
            select_manifest_entry(&manifest, ManifestSection::Platforms, "macos-x86_64", "app")
                .is_ok()
        );
        for (arch, manager) in [
            ("x86_64", LinuxPackageManager::Deb),
            ("x86_64", LinuxPackageManager::Rpm),
            ("x86_64", LinuxPackageManager::Pacman),
            ("aarch64", LinuxPackageManager::Deb),
            ("aarch64", LinuxPackageManager::Rpm),
        ] {
            let (key, suffix) = manager.release_asset(arch).unwrap();
            let entry = select_manifest_entry(
                &manifest,
                ManifestSection::SystemPackages,
                key,
                manager.expected_format(),
            )
            .unwrap();
            assert!(entry.url.ends_with(suffix));
        }
        assert!(
            select_manifest_entry(
                &manifest,
                ManifestSection::SystemPackages,
                "linux-x86_64-deb",
                "rpm"
            )
            .is_err(),
            "mismatched package format must be rejected"
        );

        // Prove existing v0.6.4 Windows/AppImage clients using cargo-packager-updater
        // 0.2.3 still deserialize the extended manifest cleanly.
        #[cfg(any(windows, target_os = "linux"))]
        {
            let compat: cargo_packager_updater::RemoteRelease =
                serde_json::from_str(&json).unwrap();
            assert_eq!(compat.version.to_string(), "9.9.9");
            assert_eq!(
                compat.download_url("windows-x86_64").unwrap().as_str(),
                "https://example.com/markion_9.9.9_x64-setup.exe"
            );
            assert_eq!(
                compat.download_url("linux-x86_64").unwrap().as_str(),
                "https://example.com/markion_9.9.9_x86_64.AppImage"
            );
            assert_eq!(
                compat.download_url("linux-aarch64").unwrap().as_str(),
                "https://example.com/markion_9.9.9_aarch64.AppImage"
            );
            assert_eq!(
                compat.download_url("macos-aarch64").unwrap().as_str(),
                "https://example.com/Markion_9.9.9_aarch64.app.tar.gz"
            );
            assert_eq!(
                compat.download_url("macos-x86_64").unwrap().as_str(),
                "https://example.com/Markion_9.9.9_x64.app.tar.gz"
            );
        }
    }

    #[test]
    fn signed_manifest_fetch_falls_back_across_endpoints_and_authenticates_payload() {
        use std::{
            io::{Read as _, Write as _},
            net::{Shutdown, TcpListener},
            thread,
        };

        let (pub_key_b64, sig_b64, payload) = test_minisign_vectors();

        let failing_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let failing_addr = failing_listener.local_addr().unwrap();
        let fallback_listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let fallback_addr = fallback_listener.local_addr().unwrap();

        let manifest_json = format!(
            r#"{{
              "version": "9.9.9",
              "platforms": {{
                "macos-aarch64": {{
                  "url": "http://{fallback_addr}/Markion_9.9.9_aarch64.app.tar.gz",
                  "signature": "{sig_b64}",
                  "format": "app"
                }}
              }},
              "system_packages": {{
                "linux-x86_64-deb": {{
                  "url": "http://{fallback_addr}/markion_9.9.9_amd64.deb",
                  "signature": "{sig_b64}",
                  "format": "deb"
                }}
              }}
            }}"#
        );

        let serve_once = |listener: &TcpListener, status: &str, body: &[u8]| {
            let (mut stream, _) = listener.accept().unwrap();
            let mut req = Vec::new();
            let mut buf = [0_u8; 512];
            loop {
                let n = stream.read(&mut buf).unwrap();
                if n == 0 {
                    break;
                }
                req.extend_from_slice(&buf[..n]);
                if req.windows(4).any(|w| w == b"\r\n\r\n") {
                    break;
                }
            }
            let header = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(header.as_bytes()).unwrap();
            stream.write_all(body).unwrap();
            stream.flush().unwrap();
            let _ = stream.shutdown(Shutdown::Write);
        };

        let fail_thread = thread::spawn(move || {
            serve_once(&failing_listener, "503 Service Unavailable", b"down");
        });
        let ok_thread = thread::spawn(move || {
            serve_once(&fallback_listener, "200 OK", manifest_json.as_bytes());
            serve_once(&fallback_listener, "200 OK", payload);
        });

        let primary_url = format!("http://{failing_addr}/update.json");
        let fallback_url = format!("http://{fallback_addr}/update.json");
        let verified = fetch_and_verify_signed_package(
            &[&primary_url, &fallback_url],
            "9.9.9",
            ManifestSection::SystemPackages,
            "linux-x86_64-deb",
            LinuxPackageManager::Deb.expected_format(),
            "_amd64.deb",
            &pub_key_b64,
        )
        .unwrap();
        assert_eq!(verified, payload);
        fail_thread.join().unwrap();
        ok_thread.join().unwrap();
    }

    #[test]
    fn macos_bundle_detection_and_osascript_helpers_enforce_safety() {
        assert_eq!(
            macos_app_bundle_from_exe(Path::new(
                "/Applications/Markion.app/Contents/MacOS/markion"
            )),
            Some(PathBuf::from("/Applications/Markion.app"))
        );
        assert_eq!(
            macos_app_bundle_from_exe(Path::new(
                "/Users/alice/Applications/Markion.app/Contents/MacOS/markion"
            )),
            Some(PathBuf::from("/Users/alice/Applications/Markion.app"))
        );
        assert_eq!(
            macos_app_bundle_from_exe(Path::new("/Users/alice/markion/target/release/markion")),
            None,
            "bare binaries must not be treated as macOS .app bundles"
        );
        assert!(macos_bundle_is_translocated(Path::new(
            "/private/var/folders/xx/yy/T/AppTranslocation/1234-5678/d/Markion.app"
        )));
        assert!(!macos_bundle_is_translocated(Path::new(
            "/Applications/Markion.app"
        )));

        let temp = tempfile::tempdir().unwrap();
        assert!(find_extracted_macos_app(temp.path()).is_err());
        let app = temp.path().join("Markion.app");
        fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        assert!(
            find_extracted_macos_app(temp.path()).is_err(),
            "bundle without Contents/MacOS/markion must fail"
        );
        fs::write(app.join("Contents/MacOS/markion"), b"bin").unwrap();
        assert_eq!(find_extracted_macos_app(temp.path()).unwrap(), app);

        let script = macos_osascript_replace_script();
        assert!(script.contains("on run argv"));
        assert!(script.contains("quoted form of targetApp"));
        assert!(script.contains("quoted form of newApp"));
        assert!(script.contains("quoted form of backupApp"));
        assert!(script.contains("with administrator privileges"));
    }

    #[test]
    fn linux_package_ownership_parsers_and_pkexec_commands_are_exact() {
        assert!(parse_dpkg_owner("markion: /usr/bin/markion\n"));
        assert!(parse_dpkg_owner("markion:amd64: /usr/bin/markion\n"));
        assert!(parse_dpkg_owner("other, markion:amd64: /usr/bin/markion\n"));
        assert!(!parse_dpkg_owner("markion-extra: /usr/bin/markion\n"));
        assert!(!parse_dpkg_owner(""));

        assert!(parse_exact_package_owner("markion\n"));
        assert!(!parse_exact_package_owner("markion-bin\n"));
        assert!(!parse_exact_package_owner(""));

        let pkg = Path::new("/tmp/markion-pkg-update-123/markion-update.deb");
        let full_tools = LinuxCommandTools {
            pkexec: true,
            apt_get: true,
            dpkg: true,
            dnf: true,
            zypper: true,
            rpm: true,
            pacman: true,
        };
        let (prog, args) =
            linux_pkexec_install_command(LinuxPackageManager::Deb, pkg, full_tools).unwrap();
        assert_eq!(prog, "pkexec");
        assert_eq!(args[0], "apt-get");
        assert_eq!(args.last().unwrap(), pkg.to_str().unwrap());

        let dpkg_only = LinuxCommandTools {
            pkexec: true,
            dpkg: true,
            ..Default::default()
        };
        let (_, args) =
            linux_pkexec_install_command(LinuxPackageManager::Deb, pkg, dpkg_only).unwrap();
        assert_eq!(args, vec!["dpkg", "-i", "--", pkg.to_str().unwrap()]);

        let rpm_pkg = Path::new("/tmp/markion-pkg-update-123/markion-update.rpm");
        let (_, args) =
            linux_pkexec_install_command(LinuxPackageManager::Rpm, rpm_pkg, full_tools).unwrap();
        assert_eq!(args[0], "dnf");
        assert!(args.contains(&"--setopt=localpkg_gpgcheck=0".to_string()));

        let zypper_only = LinuxCommandTools {
            pkexec: true,
            zypper: true,
            ..Default::default()
        };
        let (_, args) =
            linux_pkexec_install_command(LinuxPackageManager::Rpm, rpm_pkg, zypper_only).unwrap();
        assert_eq!(args[0], "zypper");
        assert!(args.contains(&"--allow-unsigned-rpm".to_string()));

        let rpm_only = LinuxCommandTools {
            pkexec: true,
            rpm: true,
            ..Default::default()
        };
        let (_, args) =
            linux_pkexec_install_command(LinuxPackageManager::Rpm, rpm_pkg, rpm_only).unwrap();
        assert_eq!(args, vec!["rpm", "-U", rpm_pkg.to_str().unwrap()]);

        let pac_pkg = Path::new("/tmp/markion-pkg-update-123/markion-update.pkg.tar.zst");
        let (_, args) =
            linux_pkexec_install_command(LinuxPackageManager::Pacman, pac_pkg, full_tools).unwrap();
        assert_eq!(
            args,
            vec!["pacman", "-U", "--noconfirm", pac_pkg.to_str().unwrap()]
        );

        let no_pkexec = LinuxCommandTools {
            pkexec: false,
            ..full_tools
        };
        assert!(linux_pkexec_install_command(LinuxPackageManager::Deb, pkg, no_pkexec).is_err());
        assert!(!no_pkexec.can_install(LinuxPackageManager::Deb));
        assert!(full_tools.can_install(LinuxPackageManager::Pacman));

        assert!(
            format_pkexec_failure(Some(126), "dismissed", "")
                .to_string()
                .contains("canceled")
        );
        assert!(
            format_pkexec_failure(Some(127), "no agent", "")
                .to_string()
                .contains("127")
        );
        assert!(
            format_pkexec_failure(Some(1), "dpkg lock error", "")
                .to_string()
                .contains("dpkg lock error")
        );
    }

    #[test]
    fn linux_arm64_downloads_do_not_fall_back_to_x86_64() {
        let mut release = release_with_version("9.9.9");
        let url = |release: &GitHubRelease, image, owner, distro| {
            browser_download_url_with_os_release_and_package(
                release, "linux", "aarch64", image, owner, distro,
            )
        };
        for (image, owner, distro, asset) in [
            (false, None, None, "arm-deb"),
            (
                false,
                Some(LinuxPackageManager::Deb),
                Some("ID=arch"),
                "arm-deb",
            ),
            (false, Some(LinuxPackageManager::Rpm), None, "arm-rpm"),
            (
                true,
                Some(LinuxPackageManager::Rpm),
                Some("ID=arch"),
                "arm-appimage",
            ),
        ] {
            assert_eq!(
                url(&release, image, owner, distro).unwrap(),
                format!("https://github.com/willmove/markion/releases/download/v9.9.9/{asset}")
            );
        }
        assert_eq!(
            url(&release, false, None, Some("ID=arch")).unwrap(),
            release.html_url
        );
        assert_eq!(
            url(&release, false, Some(LinuxPackageManager::Pacman), None).unwrap(),
            release.html_url
        );
        release
            .assets
            .retain(|asset| !asset.browser_download_url.contains("/arm-"));
        assert!(url(&release, false, None, None).is_err());
        assert!(url(&release, true, None, None).is_err());
        assert!(url(&release, false, Some(LinuxPackageManager::Rpm), None).is_err());
    }

    #[test]
    fn linux_confirmed_system_package_selects_matching_manual_fallback() {
        let release = release_with_version("9.9.9");
        let rpm_url = "https://github.com/willmove/markion/releases/download/v9.9.9/rpm";
        let deb_url = "https://github.com/willmove/markion/releases/download/v9.9.9/linux";
        let arch_url = "https://github.com/willmove/markion/releases/download/v9.9.9/arch";
        let appimage_url = "https://github.com/willmove/markion/releases/download/v9.9.9/appimage";

        assert_eq!(
            browser_download_url_with_os_release_and_package(
                &release,
                "linux",
                "x86_64",
                false,
                Some(LinuxPackageManager::Rpm),
                Some("ID=fedora\n")
            )
            .unwrap(),
            rpm_url
        );
        assert_eq!(
            browser_download_url_with_os_release_and_package(
                &release,
                "linux",
                "x86_64",
                false,
                Some(LinuxPackageManager::Deb),
                Some("ID=arch\n")
            )
            .unwrap(),
            deb_url
        );
        assert_eq!(
            browser_download_url_with_os_release_and_package(
                &release,
                "linux",
                "x86_64",
                false,
                Some(LinuxPackageManager::Pacman),
                Some("ID=debian\n")
            )
            .unwrap(),
            arch_url
        );
        assert_eq!(
            browser_download_url_with_os_release_and_package(
                &release,
                "linux",
                "x86_64",
                true,
                Some(LinuxPackageManager::Rpm),
                Some("ID=fedora\n")
            )
            .unwrap(),
            appimage_url,
            "AppImage launch must keep AppImage fallback even if an RPM is also installed"
        );
    }

    #[test]
    fn newer_github_release_yields_available_outcome() {
        // Include every supported asset so the test passes on each CI host.
        let release = release_with_version("9.9.9");
        match compare_with_running(&release) {
            UpdateCheckOutcome::Available { version, url } => {
                assert!(version.starts_with("9.9.9"));
                assert!(
                    url.starts_with(
                        "https://github.com/willmove/markion/releases/download/v9.9.9/"
                    ),
                    "url should point at the GitHub Release asset: {url}"
                );
            }
            other => panic!("expected Available, got {other:?}"),
        }
    }

    #[test]
    fn unsupported_platform_uses_the_release_page_as_browser_fallback() {
        let release = release_with_version("9.9.9");
        assert_eq!(
            browser_download_url(&release, "windows", "aarch64", false).unwrap(),
            release.html_url
        );
        assert_eq!(
            browser_download_url(&release, "freebsd", "x86_64", false).unwrap(),
            release.html_url
        );
    }

    #[test]
    fn macos_asset_follows_the_cpu_architecture() {
        let release = release_with_version("9.9.9");
        let arm64_url = "https://github.com/willmove/markion/releases/download/v9.9.9/macos";
        let x64_url = "https://github.com/willmove/markion/releases/download/v9.9.9/macos-x64";
        assert_eq!(
            browser_download_url(&release, "macos", "aarch64", false).unwrap(),
            arm64_url
        );
        assert_eq!(
            browser_download_url(&release, "macos", "x86_64", false).unwrap(),
            x64_url,
            "Intel Macs must deep-link the x64 DMG, not fall back to the Release page"
        );
    }

    #[test]
    fn linux_asset_follows_the_distribution_family() {
        let release = release_with_version("9.9.9");
        let appimage_url = "https://github.com/willmove/markion/releases/download/v9.9.9/appimage";
        let deb_url = "https://github.com/willmove/markion/releases/download/v9.9.9/linux";
        let arch_url = "https://github.com/willmove/markion/releases/download/v9.9.9/arch";
        let offered = |os_release: Option<&str>, appimage: bool| {
            browser_download_url_with_os_release(&release, "linux", "x86_64", appimage, os_release)
                .unwrap()
        };
        let arch_id = "ID=arch\n";
        let omarchy_id = "ID=omarchy\nID_LIKE=arch\n";
        let quoted_manjaro = "NAME=\"Manjaro Linux\"\nID=manjaro\nID_LIKE=\"arch\"\n";
        let endeavour = "ID=endeavouros\nID_LIKE=arch\n";
        let debian = "ID=debian\nID_LIKE=debian\n";
        for os_release in [
            Some(arch_id),
            Some(omarchy_id),
            Some(quoted_manjaro),
            Some(endeavour),
        ] {
            assert_eq!(
                offered(os_release, false),
                arch_url,
                "pacman-based {os_release:?} should be offered the native package"
            );
        }
        for os_release in [Some(debian), None] {
            assert_eq!(
                offered(os_release, false),
                deb_url,
                "deb-based or unknown {os_release:?} should keep the DEB"
            );
        }
        for os_release in [Some(arch_id), Some(debian), None] {
            assert_eq!(
                offered(os_release, true),
                appimage_url,
                "an AppImage install must keep the AppImage for {os_release:?}"
            );
        }
    }

    #[test]
    fn missing_pacman_asset_is_a_recoverable_error() {
        let mut release = release_with_version("9.9.9");
        release
            .assets
            .retain(|asset| !asset.name.ends_with("-x86_64.pkg.tar.zst"));
        let error = browser_download_url_with_os_release(
            &release,
            "linux",
            "x86_64",
            false,
            Some("ID=omarchy\nID_LIKE=arch\n"),
        )
        .unwrap_err();
        assert!(error.contains("-x86_64.pkg.tar.zst"));
    }

    #[test]
    fn missing_supported_asset_retains_the_release_page_fallback() {
        let mut release = release_with_version("9.9.9");
        release.assets.clear();
        assert!(browser_download_url(&release, "windows", "x86_64", false).is_err());
        match compare_with_running_for(&release, "windows", "x86_64", false) {
            UpdateCheckOutcome::Failed { manual_url, .. } => {
                assert_eq!(manual_url, release.html_url);
            }
            other => panic!("expected Failed, got {other:?}"),
        }
    }

    #[test]
    fn equal_or_older_github_release_is_up_to_date() {
        let release = release_with_version(env!("CARGO_PKG_VERSION"));
        assert!(matches!(
            compare_with_running(&release),
            UpdateCheckOutcome::UpToDate
        ));
    }

    #[test]
    fn unparseable_github_release_tag_is_failure() {
        let mut release = release_with_version("9.9.9");
        release.tag_name = "not-a-version".to_string();
        assert!(matches!(
            compare_with_running(&release),
            UpdateCheckOutcome::Failed { .. }
        ));
    }

    #[test]
    fn github_latest_release_json_is_parsed() {
        let release: GitHubRelease = serde_json::from_str(
            r#"{
                "tag_name": "v9.9.9",
                "html_url": "https://github.com/willmove/markion/releases/tag/v9.9.9",
                "assets": [{
                    "name": "markion_9.9.9_x64-setup.exe",
                    "browser_download_url": "https://github.com/willmove/markion/releases/download/v9.9.9/markion_9.9.9_x64-setup.exe"
                }]
            }"#,
        )
        .unwrap();

        assert_eq!(release.tag_name, "v9.9.9");
        assert_eq!(release.assets.len(), 1);
        assert_eq!(release.assets[0].name, "markion_9.9.9_x64-setup.exe");
    }

    #[test]
    #[ignore = "requires external network access to api.github.com"]
    fn live_github_latest_release_can_be_checked() {
        let release = fetch_latest_release(GITHUB_LATEST_RELEASE_API_URL).unwrap();
        assert!(release.tag_name.starts_with('v'));
        assert!(parse_semver(&release.tag_name[1..]).is_some());
        assert!(!release.assets.is_empty());
        assert!(!matches!(
            compare_with_running(&release),
            UpdateCheckOutcome::Failed { .. }
        ));
    }
}
