//! One private, connectionless channel per child. Abstract Unix sockets need
//! neither a writable home nor a cleanup file after a native driver crash.
use std::{
    io,
    os::{
        linux::net::SocketAddrExt,
        unix::{
            net::{SocketAddr, UnixDatagram},
            process::{CommandExt, ExitStatusExt},
        },
    },
    process::{Child, Command, ExitStatus},
    time::{Duration, Instant},
};

use super::plan::Attempt;

pub(super) const CHILD_ENV: &str = "MARKION_LINUX_STARTUP";
const POLL: Duration = Duration::from_millis(75);
const TIMEOUT: Duration = Duration::from_secs(15);

pub(super) fn connect(name: &str) -> io::Result<UnixDatagram> {
    let (parent, child) = name.split_once('/').ok_or(io::ErrorKind::InvalidInput)?;
    let socket = UnixDatagram::bind_addr(&SocketAddr::from_abstract_name(child)?)?;
    socket.connect_addr(&SocketAddr::from_abstract_name(parent)?)?;
    Ok(socket)
}

fn address() -> io::Result<String> {
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).map_err(|e| io::Error::other(e.to_string()))?;
    Ok(format!("markion-{:032x}", u128::from_ne_bytes(nonce)))
}

#[derive(Debug, PartialEq)]
pub(super) enum Outcome {
    Exit(i32),
    Retry { display: bool, reason: String },
}

fn status_code(status: ExitStatus) -> i32 {
    status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or_default())
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Idle,
    Display,
    Graphics,
}

impl Stage {
    fn retry(self, reason: String) -> Outcome {
        Outcome::Retry {
            display: self == Self::Display,
            reason,
        }
    }

    fn exited(self, status: ExitStatus) -> Outcome {
        if self != Self::Idle
            && matches!(
                status.signal(),
                Some(libc::SIGSEGV | libc::SIGBUS | libc::SIGILL | libc::SIGABRT | libc::SIGFPE)
            )
        {
            self.retry(format!("{self:?} driver exited with {status}"))
        } else {
            Outcome::Exit(status_code(status))
        }
    }
}

pub(super) fn launch(
    command: &mut Command,
    attempt: Attempt,
    on_ready: impl FnOnce(),
) -> io::Result<Outcome> {
    let name = address()?;
    let peer = address()?;
    let socket = UnixDatagram::bind_addr(&SocketAddr::from_abstract_name(&name)?)?;
    socket.set_read_timeout(Some(POLL))?;
    command.env(
        CHILD_ENV,
        format!("{name}/{peer} {}", serde_json::to_string(&attempt)?),
    );
    let parent = std::process::id() as libc::pid_t;
    // SAFETY: only async-signal-safe system calls run between fork and exec.
    // Cover the race where the launcher was killed just before prctl.
    unsafe {
        command.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                return Err(io::Error::last_os_error());
            }
            if libc::getppid() != parent {
                return Err(io::Error::from_raw_os_error(libc::ECANCELED));
            }
            Ok(())
        });
    }
    let mut child = command.spawn()?;
    // Never spawn a second editor after losing contact with a live one.
    match monitor(
        &socket,
        Some(peer.as_bytes()),
        &mut child,
        TIMEOUT,
        on_ready,
    ) {
        Ok(outcome) => Ok(outcome),
        Err(error) => {
            tracing::warn!(%error, "renderer monitor unavailable, waiting for editor");
            Ok(Outcome::Exit(status_code(child.wait()?)))
        }
    }
}

fn monitor(
    socket: &UnixDatagram,
    peer: Option<&[u8]>,
    child: &mut Child,
    timeout: Duration,
    on_ready: impl FnOnce(),
) -> io::Result<Outcome> {
    let mut stage = Stage::Idle;
    let mut started = Instant::now();
    let mut buf = [0; 2048];
    let mut exited = None;
    loop {
        let received = match socket.recv_from(&mut buf) {
            // Abstract socket names are visible in /proc. Accept progress
            // only from the address reserved for this worker.
            Ok((n, sender)) if sender.as_abstract_name() == peer => &buf[..n],
            Ok(_) => &[][..],
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                &[][..]
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        match received {
            b"presented" => {
                on_ready();
                // No more polling, deadlines, or retries for the lifetime of this editor.
                return Ok(Outcome::Exit(status_code(child.wait()?)));
            }
            b"stop" => return Ok(Outcome::Exit(status_code(child.wait()?))),
            b"display" => {
                stage = Stage::Display;
                started = Instant::now();
            }
            b"connected" => stage = Stage::Idle,
            b"graphics" => {
                stage = Stage::Graphics;
                started = Instant::now();
            }
            [b'!', detail @ ..] => {
                child.wait()?;
                return Ok(stage.retry(String::from_utf8_lossy(detail).into_owned()));
            }
            b"" => {
                if let Some(status) = exited {
                    return Ok(stage.exited(status));
                }
                if let Some(status) = child.try_wait()? {
                    // Drain all queued events before classifying a fast exit.
                    exited = Some(status);
                    socket.set_nonblocking(true)?;
                    continue;
                }
                if stage != Stage::Idle && started.elapsed() >= timeout {
                    child.kill()?;
                    child.wait()?;
                    return Ok(stage.retry(format!("{stage:?} timed out after {timeout:?}")));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exercise(events: &[&[u8]], script: &str) -> (Outcome, bool) {
        let (rx, tx) = UnixDatagram::pair().unwrap();
        rx.set_read_timeout(Some(Duration::from_millis(10)))
            .unwrap();
        for event in events {
            tx.send(event).unwrap();
        }
        let mut child = Command::new("/bin/sh")
            .arg("-c")
            .arg(script)
            .spawn()
            .unwrap();
        let mut ready = false;
        let outcome = monitor(&rx, None, &mut child, Duration::from_millis(80), || {
            ready = true
        })
        .unwrap();
        assert!(child.try_wait().unwrap().is_some());
        (outcome, ready)
    }

    #[test]
    fn only_graphics_faults_before_submission_retry() {
        const CRASH: &str = "ulimit -c 0; kill -SEGV $$";
        assert!(matches!(
            exercise(&[b"graphics"], CRASH),
            (Outcome::Retry { display: false, .. }, false)
        ));
        assert!(matches!(
            exercise(&[b"display"], CRASH),
            (Outcome::Retry { display: true, .. }, false)
        ));
        assert_eq!(
            exercise(&[b"display", b"connected"], CRASH),
            (Outcome::Exit(139), false)
        );
        assert_eq!(
            exercise(&[b"graphics", b"presented"], CRASH),
            (Outcome::Exit(139), true)
        );
        assert_eq!(
            exercise(&[b"graphics"], "kill -TERM $$"),
            (Outcome::Exit(143), false)
        );
        assert_eq!(exercise(&[], "exit 0"), (Outcome::Exit(0), false));
        assert_eq!(
            exercise(&[b"graphics", b"stop"], "exit 1"),
            (Outcome::Exit(1), false)
        );
    }

    #[test]
    fn timeout_kills_and_reaps_a_stalled_driver() {
        let (outcome, ready) = exercise(&[b"graphics"], "exec sleep 10");
        assert!(!ready);
        assert!(matches!(outcome, Outcome::Retry { reason, .. } if reason.contains("timed out")));
    }

    #[test]
    fn a_display_error_skips_renderer_retries() {
        assert_eq!(
            exercise(&[b"display", b"!socket missing"], "exit 1"),
            (
                Outcome::Retry {
                    display: true,
                    reason: "socket missing".into()
                },
                false
            )
        );
    }
}
