//! Optional startup observer shared by the Linux platform and its renderer.
//! The observer is process-wide and retired after the first presented window.

use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};

#[derive(Debug, PartialEq, Eq)]
pub enum Phase {
    Connecting,
    ConnectionFailed(String),
    Connected,
    Rendering,
    Presented,
    Exhausted,
}

static OBSERVER: OnceLock<fn(Phase)> = OnceLock::new();
static FINISHED: AtomicBool = AtomicBool::new(false);

pub fn observe(observer: fn(Phase)) {
    let _ = OBSERVER.set(observer);
}

pub fn report(phase: Phase) {
    if FINISHED.load(Ordering::Relaxed) {
        return;
    }
    if let Some(observer) = OBSERVER.get() {
        if matches!(phase, Phase::Presented | Phase::Exhausted) {
            FINISHED.store(true, Ordering::Relaxed);
        }
        observer(phase);
    }
}
