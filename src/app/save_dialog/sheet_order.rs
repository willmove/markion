//! On macOS 27 the Recent Places menu can leave the picker service's
//! input window behind its visible host sheet when the app becomes active.
//! Transitioning the key sheet one level above its document makes AppKit
//! order the service with it. Setting a level once before presentation
//! does not survive reactivation.
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::{MainThreadMarker, rc::Retained, runtime::ProtocolObject};
use objc2_app_kit::{
    NSNormalWindowLevel, NSSavePanel, NSWindowDidBecomeKeyNotification,
    NSWindowDidResignKeyNotification, NSWindowLevel,
};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSObjectProtocol};

pub(super) struct SheetOrder<'a> {
    panel: &'a NSSavePanel,
    observers: [Retained<ProtocolObject<dyn NSObjectProtocol>>; 2],
}

impl<'a> SheetOrder<'a> {
    pub(super) fn observe(panel: &'a NSSavePanel) -> Option<Self> {
        if !objc2::available!(macos = 27.0) {
            return None;
        }
        let center = NSNotificationCenter::defaultCenter();
        // SAFETY: AppKit exports both notification constants on all supported versions.
        let names = unsafe {
            [
                NSWindowDidBecomeKeyNotification,
                NSWindowDidResignKeyNotification,
            ]
        };
        let observers = names.map(|name| {
            let handler = RcBlock::new(|notification: NonNull<NSNotification>| {
                let Some(_main) = MainThreadMarker::new() else {
                    return;
                };
                // SAFETY: the notification is borrowed only for the synchronous callback.
                let Some(sender) = (unsafe { notification.as_ref() }).object() else {
                    return;
                };
                if let Some(sheet) = sender.downcast_ref::<NSSavePanel>() {
                    update_level(sheet, sheet.isKeyWindow());
                }
            });
            // SAFETY: observe just this panel. The block captures no thread-bound
            // state, runs on the posting thread and checks the main thread above.
            unsafe {
                center.addObserverForName_object_queue_usingBlock(
                    Some(name),
                    Some(panel),
                    None,
                    &handler,
                )
            }
        });
        Some(Self { panel, observers })
    }
}

impl Drop for SheetOrder<'_> {
    fn drop(&mut self) {
        let center = NSNotificationCenter::defaultCenter();
        for observer in &self.observers {
            // SAFETY: each token belongs to this center and is removed once.
            unsafe { center.removeObserver(observer.as_ref()) };
        }
        update_level(self.panel, false);
    }
}

fn update_level(sheet: &NSSavePanel, key: bool) {
    if let Some(target) = transition(sheet.level(), key) {
        sheet.setLevel(target);
    }
}

// Stay below floating panels. Leave custom window levels alone.
fn transition(current: NSWindowLevel, key: bool) -> Option<NSWindowLevel> {
    let active = NSNormalWindowLevel + 1;
    match (current, key) {
        (level, true) if level == NSNormalWindowLevel => Some(active),
        (level, false) if level == active => Some(NSNormalWindowLevel),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_app_kit::NSFloatingWindowLevel;

    #[test]
    fn sheet_reorders_on_every_reactivation_and_releases_on_resign() {
        let mut level = NSNormalWindowLevel;
        for _ in 0..3 {
            level = transition(level, true).unwrap();
            assert!(level > NSNormalWindowLevel && level < NSFloatingWindowLevel);
            assert_eq!(transition(level, true), None);
            level = transition(level, false).unwrap();
            assert_eq!(level, NSNormalWindowLevel);
            assert_eq!(transition(level, false), None);
        }
        for key in [true, false] {
            assert_eq!(transition(NSFloatingWindowLevel, key), None);
        }
    }
}
