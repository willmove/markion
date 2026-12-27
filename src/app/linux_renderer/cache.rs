//! Only a hint. Never store arguments, user paths or a command to execute.
use super::plan::Attempt;
use serde::{Deserialize, Serialize};
use std::{
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, Read},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    time::Duration,
};

const TTL: Duration = Duration::from_secs(7 * 24 * 3600);

#[derive(Serialize, Deserialize)]
struct Entry {
    fingerprint: u64,
    attempt: Attempt,
}

pub(super) struct Cache {
    path: PathBuf,
    fingerprint: u64,
}

impl Cache {
    pub fn detect(log_dir: &Path, executable: &Path) -> Option<Self> {
        let mut key = DefaultHasher::new();
        env!("CARGO_PKG_VERSION").hash(&mut key);
        env::consts::ARCH.hash(&mut key);
        for name in [
            "XDG_SESSION_TYPE",
            "XDG_CURRENT_DESKTOP",
            "XDG_RUNTIME_DIR",
            "WAYLAND_DISPLAY",
            "DISPLAY",
            "DRI_PRIME",
            "MESA_LOADER_DRIVER_OVERRIDE",
            "__EGL_VENDOR_LIBRARY_FILENAMES",
            "VK_DRIVER_FILES",
            "VK_ICD_FILENAMES",
            "VK_LOADER_LAYERS_DISABLE",
        ] {
            env::var_os(name).hash(&mut key);
        }
        // A compositor can appear later at the same advertised address.
        if let Some(display) = env::var_os("WAYLAND_DISPLAY") {
            let socket =
                PathBuf::from(env::var_os("XDG_RUNTIME_DIR").unwrap_or_default()).join(display);
            fs::metadata(socket)
                .ok()
                .map(|m| (m.dev(), m.ino()))
                .hash(&mut key);
        }
        // AppImage mount points are ephemeral. Use the outer file when available.
        let package = env::var_os("APPIMAGE").map(PathBuf::from);
        let mount = env::var_os("APPDIR").map(PathBuf::from);
        if let Some(paths) = env::var_os("LD_LIBRARY_PATH") {
            for path in env::split_paths(&paths) {
                match &mount {
                    Some(root) if package.is_some() && path.starts_with(root) => {
                        path.strip_prefix(root).unwrap().hash(&mut key);
                    }
                    _ => path.hash(&mut key),
                }
            }
        }
        for path in [
            package.as_deref().unwrap_or(executable),
            Path::new("/usr/share/vulkan/icd.d"),
            Path::new("/etc/vulkan/icd.d"),
            Path::new("/usr/share/glvnd/egl_vendor.d"),
            Path::new("/etc/ld.so.cache"),
            Path::new("/dev/dri"),
            Path::new("/sys/class/drm"),
        ] {
            path.hash(&mut key);
            fs::metadata(path)
                .ok()
                .map(|m| (m.len(), m.mtime(), m.mtime_nsec(), m.mode()))
                .hash(&mut key);
        }
        // A VM can boot the same image with a completely different virtual GPU.
        for path in ["/proc/sys/kernel/osrelease", "/sys/module/nvidia/version"] {
            fs::read(path).ok().hash(&mut key);
        }
        if let Ok(cards) = fs::read_dir("/sys/class/drm") {
            let mut devices: Vec<_> = cards
                .flatten()
                .filter(|e| e.file_name().as_encoded_bytes().starts_with(b"renderD"))
                .map(|entry| entry.path().join("device"))
                .collect();
            devices.sort();
            for device in devices {
                for field in ["vendor", "device", "driver/module/version"] {
                    fs::read(device.join(field)).ok().hash(&mut key);
                }
            }
        }
        Some(Self {
            path: log_dir.parent()?.join("linux-renderer-v1.json"),
            fingerprint: key.finish(),
        })
    }

    pub fn read(&self) -> Option<Attempt> {
        let metadata = fs::symlink_metadata(&self.path).ok()?;
        if !metadata.is_file()
            || metadata.len() > 1024
            || metadata.modified().ok()?.elapsed().ok()? > TTL
        {
            return None;
        }
        let file = fs::File::open(&self.path).ok()?;
        let entry: Entry = serde_json::from_reader(file.take(1024)).ok()?;
        (entry.fingerprint == self.fingerprint).then_some(entry.attempt)
    }

    pub fn forget(&self, attempt: Attempt) {
        if self.read() == Some(attempt) {
            let _ = fs::remove_file(&self.path);
        }
    }

    pub fn save(&self, attempt: Attempt) -> io::Result<()> {
        let mut staged = tempfile::NamedTempFile::new_in(self.path.parent().unwrap())?;
        serde_json::to_writer(
            &mut staged,
            &Entry {
                fingerprint: self.fingerprint,
                attempt,
            },
        )?;
        staged.persist(&self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::linux_renderer::plan::{Backend, Display};
    #[test]
    fn only_recent_valid_matches_are_used() {
        let dir = tempfile::tempdir().unwrap();
        let mut cache = Cache {
            path: dir.path().join("test.json"),
            fingerprint: 123,
        };
        let attempt = Attempt {
            display: Display::X11,
            backend: Backend::Gl,
        };
        assert_eq!(cache.read(), None);
        cache.save(attempt).unwrap();
        assert_eq!(cache.read(), Some(attempt));
        cache.forget(attempt);
        assert_eq!(cache.read(), None);
        cache.save(attempt).unwrap();
        cache.fingerprint += 1;
        assert_eq!(cache.read(), None);
        cache.fingerprint -= 1;
        fs::File::options()
            .write(true)
            .open(&cache.path)
            .unwrap()
            .set_modified(std::time::SystemTime::now() - TTL - Duration::from_secs(1))
            .unwrap();
        assert_eq!(cache.read(), None);
        fs::write(&cache.path, b"{").unwrap();
        assert_eq!(cache.read(), None);
    }
}
