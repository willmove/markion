//! A bounded list of distinct launch configurations. Device selection inside a
//! system attempt belongs to wgpu, which can match the compositor's GPU.
use super::fallback::FallbackMode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Display {
    Wayland,
    X11,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Backend {
    System,
    Gl,
    Vulkan,
    Bundled,
    SoftwareGl,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Attempt {
    pub display: Display,
    pub backend: Backend,
}

pub(super) struct Options {
    pub wayland: bool,
    pub x11: bool,
    pub bundled: bool,
    pub mode: FallbackMode,
    pub explicit_backend: bool,
}

impl Options {
    pub fn candidates(&self) -> Vec<Attempt> {
        let mut displays = Vec::new();
        if self.wayland {
            displays.push(Display::Wayland);
        }
        if self.x11 {
            displays.push(Display::X11);
        }

        let mut attempts = Vec::new();
        let mut add = |backend| {
            attempts.extend(displays.iter().map(|&display| Attempt { display, backend }));
        };
        if self.mode == FallbackMode::Force && self.bundled {
            add(Backend::Bundled);
            return attempts;
        }
        add(Backend::System);
        // Separate processes allow GL to work even when Vulkan enumeration
        // itself crashes, and vice versa.
        let automatic = !self.explicit_backend && self.mode == FallbackMode::Auto;
        if automatic {
            add(Backend::Gl);
            add(Backend::Vulkan);
            add(Backend::SoftwareGl);
        }
        if self.bundled && self.mode != FallbackMode::Disabled {
            add(Backend::Bundled);
        }
        attempts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefer_native_and_try_each_supported_pair_once() {
        let mut options = Options {
            wayland: true,
            x11: true,
            bundled: true,
            mode: FallbackMode::Auto,
            explicit_backend: false,
        };
        let attempts = options.candidates();
        assert_eq!(attempts.last().unwrap().backend, Backend::Bundled);
        assert_eq!(
            attempts[0],
            Attempt {
                display: Display::Wayland,
                backend: Backend::System
            }
        );
        assert_eq!(
            attempts[1],
            Attempt {
                display: Display::X11,
                backend: Backend::System
            }
        );
        for (i, item) in attempts.iter().enumerate() {
            assert!(!attempts[..i].contains(item));
        }
        options.wayland = false;
        options.bundled = false;
        let backends = || {
            options
                .candidates()
                .iter()
                .map(|a| a.backend)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            backends(),
            [
                Backend::System,
                Backend::Gl,
                Backend::Vulkan,
                Backend::SoftwareGl
            ]
        );
        options.x11 = false;
        assert!(options.candidates().is_empty());
    }

    #[test]
    fn respect_overrides_without_recursive_fallback() {
        let mut options = Options {
            wayland: false,
            x11: true,
            bundled: true,
            mode: FallbackMode::Force,
            explicit_backend: false,
        };
        assert_eq!(options.candidates()[0].backend, Backend::Bundled);
        assert_eq!(options.candidates().len(), 1);
        options.mode = FallbackMode::Disabled;
        assert_eq!(options.candidates().len(), 1);
        assert_eq!(options.candidates()[0].backend, Backend::System);
        options.mode = FallbackMode::Auto;
        options.explicit_backend = true;
        let attempts = options.candidates();
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[1].backend, Backend::Bundled);
    }
}
