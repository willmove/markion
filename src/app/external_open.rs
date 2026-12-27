//! Local handoff for file-manager and command-line document opens.

use std::{
    fs::{self, File, TryLockError},
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    path::Path,
    time::Duration,
};

use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    sync::mpsc,
};

use super::*;

const HANDOFF_TIMEOUT: Duration = Duration::from_secs(1);
const MAX_REQUEST_BYTES: usize = 4 * 1024 * 1024;
const ACK: u8 = 1;
/// Explorer can start a separate process for each path in a selection.
const SELECTION_WINDOW: Duration = Duration::from_millis(200);
const MAX_SELECTION_WAIT: Duration = Duration::from_secs(1);
/// Loopback connects either succeed or are refused immediately, so a long
/// budget only lets an unrelated process holding a reused port extend the
/// window during which the registry lock is held.
const CONNECT_TIMEOUT: Duration = Duration::from_millis(250);
/// Stale descriptors from crashed processes accumulate in the registry
/// directory (13 were observed on a real profile). Only the newest few can
/// plausibly be the live window, and every extra attempt extends the locked
/// window.
const MAX_FORWARD_ATTEMPTS: usize = 3;
/// A process holding the registry lock must never be able to freeze a launch
/// before a window exists.
const LOCK_TIMEOUT: Duration = Duration::from_secs(3);
const LOCK_POLL_INTERVAL: Duration = Duration::from_millis(10);

pub(super) struct OpenRequest {
    pub paths: Vec<PathBuf>,
    pub activation_token: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct WireRequest {
    // PathBuf's Serde implementation requires Unicode. OsString preserves the
    // original Unix bytes or Windows UTF-16 code units across the local handoff.
    paths: Vec<OsString>,
    activation_token: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Endpoint {
    port: u16,
    pid: u32,
    token: [u8; 32],
}

pub(super) struct Registration {
    listener: tokio::task::JoinHandle<()>,
    _endpoint: tempfile::NamedTempFile,
}

impl Drop for Registration {
    fn drop(&mut self) {
        self.listener.abort();
    }
}

pub(super) enum Route {
    Forwarded,
    Local(Registration),
}

pub(super) fn registry_dir() -> PathBuf {
    let root = markion::default_config_dir().join("external-open-v1");
    // A running window on another Linux display cannot be brought forward.
    #[cfg(target_os = "linux")]
    {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut scope = DefaultHasher::new();
        for key in ["XDG_RUNTIME_DIR", "WAYLAND_DISPLAY", "DISPLAY"] {
            env::var_os(key).hash(&mut scope);
        }
        root.join(format!("{:016x}", scope.finish()))
    }
    #[cfg(not(target_os = "linux"))]
    root
}

/// Serialize discovery and registration so simultaneous cold starts cannot
/// each decide that there is no instance to receive the documents.
pub(super) fn route(
    root: &Path,
    request: Option<OpenRequest>,
    incoming: mpsc::UnboundedSender<OpenRequest>,
) -> io::Result<Route> {
    route_with_runtime(root, request, incoming, network::runtime_handle)
}

fn route_with_runtime(
    root: &Path,
    request: Option<OpenRequest>,
    incoming: mpsc::UnboundedSender<OpenRequest>,
    runtime_handle: impl FnOnce() -> tokio::runtime::Handle,
) -> io::Result<Route> {
    route_with_lock_timeout(root, request, incoming, runtime_handle, LOCK_TIMEOUT)
}

/// Serialize discovery and registration so simultaneous cold starts cannot
/// each decide that there is no instance to receive the documents.
///
/// The lock is taken with a bounded wait: a holder that is stuck — for example
/// inside a handoff attempt — must not freeze the next launch before a window
/// exists. A launch that cannot take the lock in time skips forwarding and
/// registers locally, so the requested paths still open in the new window.
fn route_with_lock_timeout(
    root: &Path,
    request: Option<OpenRequest>,
    incoming: mpsc::UnboundedSender<OpenRequest>,
    runtime_handle: impl FnOnce() -> tokio::runtime::Handle,
    lock_timeout: Duration,
) -> io::Result<Route> {
    fs::create_dir_all(root)?;
    let lock = File::options()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join("registry.lock"))?;
    let locked = acquire_registry_lock(&lock, lock_timeout);
    if !locked {
        tracing::warn!("external open registry lock unavailable; starting locally");
    }

    if locked && let Some(request) = request {
        let request = WireRequest {
            paths: request
                .paths
                .into_iter()
                .map(PathBuf::into_os_string)
                .collect(),
            activation_token: request.activation_token,
        };
        let payload = serde_json::to_vec(&request)?;
        if payload.len() <= MAX_REQUEST_BYTES && forward(root, &payload)? {
            return Ok(Route::Forwarded);
        }
    }

    let runtime = runtime_handle();
    let listener = {
        let _enter = runtime.enter();
        let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        listener.set_nonblocking(true)?;
        tokio::net::TcpListener::from_std(listener)?
    };
    let token = random_bytes()?;
    let endpoint = Endpoint {
        port: listener.local_addr()?.port(),
        pid: std::process::id(),
        token,
    };
    let mut file = tempfile::Builder::new().suffix(".json").tempfile_in(root)?;
    serde_json::to_writer(file.as_file_mut(), &endpoint)?;
    let listener = runtime.spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let incoming = incoming.clone();
            tokio::spawn(async move {
                let _ =
                    tokio::time::timeout(HANDOFF_TIMEOUT, receive(stream, &token, incoming)).await;
            });
        }
    });
    Ok(Route::Local(Registration {
        listener,
        _endpoint: file,
    }))
}

/// Take the registry lock without ever waiting longer than `timeout`.
///
/// Returns `false` when the lock is still held at the deadline or cannot be
/// locked at all, so the caller starts locally instead of stalling.
fn acquire_registry_lock(lock: &File, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        match lock.try_lock() {
            Ok(()) => return true,
            Err(TryLockError::WouldBlock) => {}
            Err(TryLockError::Error(_)) => return false,
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(LOCK_POLL_INTERVAL);
    }
}

fn forward(root: &Path, payload: &[u8]) -> io::Result<bool> {
    let mut endpoints: Vec<_> = fs::read_dir(root)?
        .flatten()
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
        .collect();
    endpoints.sort_by_cached_key(|entry| {
        std::cmp::Reverse(entry.metadata().and_then(|meta| meta.modified()).ok())
    });
    endpoints.truncate(MAX_FORWARD_ATTEMPTS);
    for entry in endpoints {
        let path = entry.path();
        let Ok(endpoint) = File::open(&path)
            .map_err(serde_json::Error::io)
            .and_then(serde_json::from_reader::<_, Endpoint>)
        else {
            continue;
        };
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, endpoint.port));
        let mut stream = match TcpStream::connect_timeout(&address, CONNECT_TIMEOUT) {
            Ok(stream) => stream,
            Err(error) if error.kind() == io::ErrorKind::ConnectionRefused => {
                let _ = fs::remove_file(&path);
                continue;
            }
            Err(_) => continue,
        };
        if send(&mut stream, &endpoint, payload).is_ok() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn random_bytes() -> io::Result<[u8; 32]> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|error| io::Error::other(error.to_string()))?;
    Ok(bytes)
}

fn proof(token: &[u8; 32], challenge: &[u8; 32], role: &[u8]) -> Hmac<Sha256> {
    let mut mac = Hmac::<Sha256>::new_from_slice(token).expect("valid HMAC key");
    mac.update(role);
    mac.update(challenge);
    mac
}

fn send(stream: &mut TcpStream, endpoint: &Endpoint, payload: &[u8]) -> io::Result<()> {
    stream.set_read_timeout(Some(HANDOFF_TIMEOUT))?;
    stream.set_write_timeout(Some(HANDOFF_TIMEOUT))?;
    let challenge = random_bytes()?;
    stream.write_all(&challenge)?;
    stream.write_all(
        &proof(&endpoint.token, &challenge, b"client")
            .finalize()
            .into_bytes(),
    )?;
    let mut response = [0; 32];
    stream.read_exact(&mut response)?;
    // A port from a stale descriptor may have been reused by another process.
    // Authenticate the listener before exposing any paths or activation token.
    proof(&endpoint.token, &challenge, b"server")
        .verify_slice(&response)
        .map_err(|_| io::Error::new(io::ErrorKind::PermissionDenied, "invalid listener proof"))?;
    // Give the receiver the launcher's foreground permission while it is
    // still available. A denied grant leaves ordinary activation available.
    #[cfg(windows)]
    let _ =
        unsafe { windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(endpoint.pid) };
    stream.write_all(&(payload.len() as u32).to_be_bytes())?;
    stream.write_all(payload)?;
    let mut ack = [0];
    stream.read_exact(&mut ack)?;
    if ack != [ACK] {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "external open rejected",
        ));
    }
    Ok(())
}

async fn receive(
    mut stream: tokio::net::TcpStream,
    token: &[u8; 32],
    incoming: mpsc::UnboundedSender<OpenRequest>,
) -> io::Result<()> {
    let mut challenge = [0; 32];
    let mut response = [0; 32];
    stream.read_exact(&mut challenge).await?;
    stream.read_exact(&mut response).await?;
    if proof(token, &challenge, b"client")
        .verify_slice(&response)
        .is_err()
    {
        return Ok(());
    }
    stream
        .write_all(&proof(token, &challenge, b"server").finalize().into_bytes())
        .await?;
    let length = stream.read_u32().await? as usize;
    if length > MAX_REQUEST_BYTES {
        return Ok(());
    }
    let mut payload = vec![0; length];
    stream.read_exact(&mut payload).await?;
    let request: WireRequest = serde_json::from_slice(&payload)?;
    let paths: Vec<_> = request.paths.into_iter().map(PathBuf::from).collect();
    if paths.is_empty() || paths.iter().any(|path| !path.is_absolute()) {
        return Ok(());
    }
    // Do not acknowledge paths in a process that may be discarded before
    // first presentation. The existing handoff timeout bounds this wait.
    #[cfg(target_os = "linux")]
    while linux_renderer::starting() {
        tokio::time::sleep(LOCK_POLL_INTERVAL).await;
    }
    incoming
        .send(OpenRequest {
            paths,
            activation_token: request.activation_token,
        })
        .map_err(io::Error::other)?;
    stream.write_u8(ACK).await
}

/// Keep native URL decoding in the launcher layer. This accepts only local
/// file URLs and lets the URL library decode percent-encoded path bytes.
#[cfg(any(target_os = "macos", test))]
pub(super) fn file_url_paths(urls: Vec<String>) -> Vec<PathBuf> {
    urls.into_iter()
        .filter_map(|url| reqwest::Url::parse(&url).ok()?.to_file_path().ok())
        .collect()
}

#[cfg(target_os = "macos")]
pub(super) fn spawn_independent(paths: &[PathBuf]) -> io::Result<()> {
    // LaunchServices already routed this event to our app. Start the actual
    // executable so the next process receives paths as arguments.
    let mut child = Command::new(env::current_exe()?).args(paths).spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

pub(super) fn receive_in_window(
    window: gpui::WindowHandle<MarkionApp>,
    mut incoming: mpsc::UnboundedReceiver<OpenRequest>,
    starting_paths: Vec<PathBuf>,
    registration: Option<Registration>,
    cx: &App,
) -> gpui::Task<()> {
    cx.spawn(async move |cx| {
        let _registration = registration;
        let mut startup = !starting_paths.is_empty();
        let mut request = if startup {
            Some(OpenRequest {
                paths: starting_paths,
                activation_token: None,
            })
        } else {
            incoming.recv().await
        };
        while let Some(mut batch) = request {
            // Activate on the initial request while foreground permission is
            // fresh, and use a later token if the shell supplied one then.
            if window
                .update(cx, |_, window, cx| {
                    cx.activate(true);
                    window.activate_window_with_token(batch.activation_token.take());
                })
                .is_err()
            {
                break;
            }
            let deadline = Instant::now() + MAX_SELECTION_WAIT;
            loop {
                let wait = SELECTION_WINDOW.min(deadline.saturating_duration_since(Instant::now()));
                let timer = cx.background_executor().timer(wait);
                tokio::select! {
                    biased;
                    _ = timer => break,
                    next = incoming.recv() => {
                        let Some(mut next) = next else { break };
                        batch.paths.append(&mut next.paths);
                        batch.activation_token = next.activation_token.or(batch.activation_token);
                    }
                }
            }
            let Ok(open) = window.update(cx, |app, window, cx| {
                if batch.activation_token.is_some() {
                    window.activate_window_with_token(batch.activation_token);
                }
                app.open_external_documents(batch.paths, startup, cx)
            }) else {
                break;
            };
            open.await;
            startup = false;
            request = incoming.recv().await;
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_open_routes_a_native_path_batch_and_recovers_after_exit() {
        let profile = tempfile::tempdir().unwrap();
        let root = profile.path();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let route = |request, incoming| {
            route_with_runtime(root, request, incoming, || runtime.handle().clone())
        };
        let (first_tx, mut first_rx) = mpsc::unbounded_channel();
        let Route::Local(first) = route(None, first_tx).unwrap() else {
            panic!("first launch should run locally");
        };
        let (other_tx, _other_rx) = mpsc::unbounded_channel();
        let paths = vec![
            root.join("with spaces #.md"),
            root.join("文档.markdown"),
            #[cfg(unix)]
            {
                use std::os::unix::ffi::OsStringExt;
                root.join(OsString::from_vec(b"invalid-utf8-\xff.md".to_vec()))
            },
        ];
        let request = || OpenRequest {
            paths: paths.clone(),
            activation_token: Some("compositor-token".into()),
        };
        assert!(matches!(
            route(Some(request()), other_tx.clone()).unwrap(),
            Route::Forwarded,
        ));
        let forwarded = first_rx.try_recv().unwrap();
        assert_eq!(forwarded.paths, paths);
        assert_eq!(
            forwarded.activation_token.as_deref(),
            Some("compositor-token")
        );

        // An opt-out launch keeps its own process even if another is running.
        let Route::Local(second) = route(None, other_tx.clone()).unwrap() else {
            panic!("opt-out should run locally");
        };
        assert!(first_rx.try_recv().is_err());
        drop(first);
        drop(second);

        // After both processes exit, the same request starts a normal window.
        assert!(matches!(
            route(Some(request()), other_tx).unwrap(),
            Route::Local(_),
        ));
    }

    #[test]
    fn external_open_starts_locally_when_the_registry_lock_is_held() {
        let profile = tempfile::tempdir().unwrap();
        let root = profile.path();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        // A live registration that would normally receive the handoff.
        let (first_tx, mut first_rx) = mpsc::unbounded_channel();
        let Route::Local(first) =
            route_with_runtime(root, None, first_tx, || runtime.handle().clone()).unwrap()
        else {
            panic!("first launch should run locally");
        };
        // Another process holds the registry lock for longer than this launch
        // is willing to wait.
        let holder = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join("registry.lock"))
            .unwrap();
        holder.lock().unwrap();

        let (other_tx, _other_rx) = mpsc::unbounded_channel();
        let paths = vec![root.join("held.md")];
        let started = Instant::now();
        let route = route_with_lock_timeout(
            root,
            Some(OpenRequest {
                paths: paths.clone(),
                activation_token: None,
            }),
            other_tx,
            || runtime.handle().clone(),
            Duration::from_millis(100),
        )
        .unwrap();
        let elapsed = started.elapsed();

        assert!(
            matches!(route, Route::Local(_)),
            "a held lock must not forward or stall the launch"
        );
        assert!(
            first_rx.try_recv().is_err(),
            "a launch that never took the lock must not hand off"
        );
        assert!(
            elapsed >= Duration::from_millis(100),
            "the launch must wait out its bounded lock window, took {elapsed:?}"
        );
        assert!(
            elapsed < Duration::from_secs(30),
            "the launch must not wait for the lock holder, took {elapsed:?}"
        );
        drop(holder);
        drop(first);
    }

    #[test]
    fn external_open_bounds_handoff_attempts_to_the_newest_descriptors() {
        let profile = tempfile::tempdir().unwrap();
        let root = profile.path();
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        // Descriptors that accept a connection but never answer: without a cap
        // every stale descriptor would wait out the full handoff timeout while
        // the registry lock is held.
        let accepted = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut listeners = Vec::new();
        for index in 0..6u8 {
            let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            let endpoint = Endpoint {
                port: listener.local_addr().unwrap().port(),
                pid: std::process::id(),
                token: [index; 32],
            };
            std::fs::write(
                root.join(format!("stale-{index}.json")),
                serde_json::to_vec(&endpoint).unwrap(),
            )
            .unwrap();
            listeners.push(listener);
        }
        for listener in listeners {
            let accepted = accepted.clone();
            std::thread::spawn(move || {
                let mut held = Vec::new();
                while let Ok((stream, _)) = listener.accept() {
                    accepted.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    // Answer nothing; the client waits out its read timeout.
                    held.push(stream);
                }
            });
        }

        let (tx, _rx) = mpsc::unbounded_channel();
        let route = route_with_runtime(
            root,
            Some(OpenRequest {
                paths: vec![root.join("stale.md")],
                activation_token: None,
            }),
            tx,
            || runtime.handle().clone(),
        )
        .unwrap();

        assert!(
            matches!(route, Route::Local(_)),
            "unresponsive descriptors must not stall the launch"
        );
        assert!(
            accepted.load(std::sync::atomic::Ordering::SeqCst) <= MAX_FORWARD_ATTEMPTS,
            "handoff attempts must stay bounded, saw {}",
            accepted.load(std::sync::atomic::Ordering::SeqCst)
        );
    }

    #[cfg(unix)]
    #[test]
    fn finder_file_urls_preserve_spaces_hashes_and_non_ascii_names() {
        let paths = file_url_paths(vec![
            "file:///tmp/notes%20%231.md".into(),
            "file:///tmp/%E6%96%87%E6%A1%A3.markdown".into(),
            "https://example.com/notes.md".into(),
        ]);
        assert_eq!(
            paths,
            vec![
                PathBuf::from("/tmp/notes #1.md"),
                PathBuf::from("/tmp/文档.markdown")
            ],
        );
    }
}
