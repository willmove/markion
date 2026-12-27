//! Keep native driver faults outside the launcher. Only the child initializes
//! GPUI, registers a window or processes document paths.
mod cache;
mod plan;
mod watch;

use super::{bootstrap, renderer_fallback as fallback, startup_alert::StartupFailureKind};
use cache::Cache;
use fallback::FallbackMode;
use gpui::linux_graphics::{self, Phase};
use plan::{Attempt, Backend, Display, Options};
use std::{
    env, io,
    os::unix::{net::UnixDatagram, process::CommandExt},
    path::Path,
    process::{self, Command},
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};
use watch::Outcome;

struct Worker {
    channel: UnixDatagram,
    attempt: Attempt,
}

static WORKER: OnceLock<Worker> = OnceLock::new();
static PRESENTED: AtomicBool = AtomicBool::new(false);
static CONNECTING: AtomicBool = AtomicBool::new(false);

pub(super) fn starting() -> bool {
    WORKER.get().is_some() && !PRESENTED.load(Ordering::Acquire)
}

pub(super) fn windowing(app: gpui::Application) -> gpui::Application {
    if WORKER
        .get()
        .is_some_and(|worker| worker.attempt.display == Display::X11)
    {
        // Keep the original session variables for activation, child processes
        // and single-instance discovery even when connecting through XWayland.
        let mut display = gpui::GraphicalEnvironment::detect();
        display.wayland_display = None;
        return app.with_windowing(gpui::WindowingRequest::Windowed(display));
    }
    app
}

fn progress(phase: Phase) {
    let Some(worker) = WORKER.get() else { return };
    CONNECTING.store(phase == Phase::Connecting, Ordering::Release);
    let event: &[u8] = match phase {
        Phase::Connecting => b"display",
        Phase::ConnectionFailed(reason) => fail(&reason),
        Phase::Connected => b"connected",
        Phase::Rendering => b"graphics",
        Phase::Presented => b"presented",
        Phase::Exhausted => fail("repeated frame submission failures"),
    };
    let _ = worker.channel.send(event);
    if phase == Phase::Presented {
        PRESENTED.store(true, Ordering::Release);
        tracing::info!(?worker.attempt, "first frame submitted");
    }
}

fn fail(reason: &str) -> ! {
    if let Some(worker) = WORKER.get() {
        let _ = worker.channel.send(format!("!{reason}").as_bytes());
    }
    process::exit(1)
}

pub(super) fn startup_error(kind: StartupFailureKind, reason: &str) -> bool {
    if starting() && (kind == StartupFailureKind::Renderer || CONNECTING.load(Ordering::Acquire)) {
        fail(reason);
    }
    // Leave unrelated failures to the native alert. Waiting for its user
    // acknowledgement must never hit a graphics deadline.
    if let Some(worker) = WORKER.get() {
        let _ = worker.channel.send(b"stop");
        return true;
    }
    false
}

fn configure(command: &mut Command, backend: Backend, stack: Option<&Path>) {
    match backend {
        Backend::System => {}
        Backend::Gl | Backend::SoftwareGl => {
            command.env("WGPU_BACKEND", "gl");
            if backend == Backend::SoftwareGl {
                command.env("LIBGL_ALWAYS_SOFTWARE", "1");
            }
        }
        Backend::Vulkan => {
            command.env("WGPU_BACKEND", "vulkan");
        }
        Backend::Bundled => {
            let stack = stack.expect("bundled candidate requires a private driver");
            command.envs(fallback::fallback_environment(
                stack,
                env::var_os("LD_LIBRARY_PATH").as_deref(),
            ));
            for name in [
                "VK_INSTANCE_LAYERS",
                "VK_LOADER_LAYERS_ENABLE",
                "VK_LOADER_LAYERS_ALLOW",
            ] {
                command.env_remove(name);
            }
        }
    }
}

fn has_value(name: &str) -> bool {
    env::var_os(name).is_some_and(|value| !value.is_empty())
}

/// Must run before starting logging or background threads. An internal marker
/// belongs to exactly one exec, never to a future window or an updater.
pub(super) fn start() -> io::Result<Option<i32>> {
    if let Some(marker) = env::var_os(watch::CHILD_ENV) {
        // SAFETY: called only by main before it starts any other threads.
        unsafe { env::remove_var(watch::CHILD_ENV) };
        if let Some((name, encoded)) = marker.to_str().and_then(|s| s.split_once(' '))
            && let Ok(attempt) = serde_json::from_str(encoded)
            && let Ok(channel) = watch::connect(name)
        {
            let _ = WORKER.set(Worker { channel, attempt });
            linux_graphics::observe(progress);
        }
        return Ok(None);
    }

    let exe = env::current_exe()?;
    let stack = fallback::bundled_stack_dir(&exe);
    let options = Options {
        wayland: has_value("WAYLAND_DISPLAY"),
        x11: has_value("DISPLAY"),
        bundled: stack.is_some() && !fallback::software_stack_active(),
        mode: fallback::FallbackMode::from_env(),
        explicit_backend: has_value("WGPU_BACKEND"),
    };
    let mut attempts = options.candidates();
    let diagnose = env::args_os()
        .skip(1)
        .eq([std::ffi::OsStr::new("--diagnose")]);
    if diagnose {
        println!(
            "Markion {} linux-{}",
            env!("CARGO_PKG_VERSION"),
            env::consts::ARCH
        );
        println!(
            "WAYLAND_DISPLAY={} DISPLAY={} bundled_vulkan={}",
            options.wayland, options.x11, options.bundled
        );
        println!(
            "software_vulkan={:?} WGPU_BACKEND={:?}",
            options.mode,
            env::var_os("WGPU_BACKEND")
        );
        println!(
            "DRI={} EGL={} Vulkan ICDs={}",
            Path::new("/dev/dri").is_dir(),
            Path::new("/usr/share/glvnd/egl_vendor.d").is_dir(),
            Path::new("/usr/share/vulkan/icd.d").is_dir()
        );
    }
    if attempts.is_empty() || has_value("WAYLAND_SOCKET") {
        // An inherited Wayland file descriptor is single-use.
        if diagnose {
            println!(
                "direct_start=true WAYLAND_SOCKET={}",
                has_value("WAYLAND_SOCKET")
            );
        }
        return Ok(diagnose.then_some(0));
    }
    let log_dir = markion::init_logging();
    let cache = (options.mode == FallbackMode::Auto
        && !options.explicit_backend
        && ![
            "VK_ICD_FILENAMES",
            "VK_DRIVER_FILES",
            "LIBGL_ALWAYS_SOFTWARE",
            "GPUI_DEVICE_ID",
            "MARKION_SIMULATE_RENDERER_FAILURE",
        ]
        .iter()
        .any(|name| has_value(name)))
    .then(|| Cache::detect(log_dir.as_deref()?, &exe))
    .flatten();
    let cached = cache.as_ref().and_then(Cache::read);
    if let Some(index) = attempts.iter().position(|a| Some(*a) == cached) {
        attempts[..=index].rotate_right(1);
    }
    if diagnose {
        println!("cached={cached:?} candidates={attempts:?}");
        return Ok(Some(0));
    }

    let mut failures = Vec::new();
    let mut software_failed = false;
    while !attempts.is_empty() {
        let attempt = attempts.remove(0);
        let mut command = Command::new(&exe);
        if let Some(name) = env::args_os().next() {
            command.arg0(name);
        }
        command.args(env::args_os().skip(1));
        command.env_remove("MARKION_PACMAN_RENDERER_STATE");
        configure(&mut command, attempt.backend, stack.as_deref());
        tracing::info!(
            ?attempt,
            cached = Some(attempt) == cached,
            "starting Linux editor"
        );
        if attempt.backend == Backend::Bundled {
            tracing::warn!(
                "restarting Markion on the bundled software Vulkan driver (Mesa lavapipe)"
            );
        }
        let outcome = watch::launch(&mut command, attempt, || {
            if let Some(cache) = &cache
                && cached != Some(attempt)
                && let Err(error) = cache.save(attempt)
            {
                tracing::debug!(%error, "could not cache renderer choice");
            }
        })?;
        match outcome {
            Outcome::Exit(code) => return Ok(Some(code)),
            Outcome::Retry { display, reason } => {
                if cached == Some(attempt)
                    && let Some(cache) = &cache
                {
                    cache.forget(attempt);
                }
                tracing::warn!(?attempt, %reason, "Linux graphics attempt failed");
                failures.push(format!(
                    "{:?}/{:?}: {reason}",
                    attempt.display, attempt.backend
                ));
                if display {
                    attempts.retain(|a| a.display != attempt.display);
                } else if attempt.backend == Backend::Bundled {
                    software_failed = true;
                    attempts.retain(|a| a.backend != Backend::Bundled);
                }
            }
        }
    }
    // Keep the Arch launcher responsible for its system Lavapipe retry.
    fallback::record_pacman_renderer_phase("initializing");
    if fallback::request_pacman_renderer_retry() {
        return Ok(Some(1));
    }
    bootstrap::show_startup_failure(
        StartupFailureKind::Renderer,
        software_failed,
        &failures.join("\n"),
        log_dir.as_deref(),
    );
}
