# wgpu-hal 31.0.1 in Markion

The source comes from the locked [wgpu-hal 31.0.1 crate](https://crates.io/crates/wgpu-hal/31.0.1).
The archive SHA-256 is `97ba5a341557bbb85a670e1f710ea500d069013d4add5b23eea7548a3755e2db`.
The import keeps the build script, normalized Cargo manifest, library sources,
README and both licenses. Example targets and their files are omitted.

The Linux compatibility changes are in two files.

- `src/gles/egl.rs` passes the X11 screen to EGL. Mesa 20.0 can crash
  during initialization with the default display and a terminator-only list.
  The desktop GL 3.x presentation path selects the back buffer with
  `glDrawBuffer` because the plural call rejects `GL_BACK` there.
- `src/gles/adapter.rs` checks the desktop GLSL target before exposing
  compute and storage buffers. Mesa can advertise the extensions while the
  shader compiler targets GLSL 330. Without the check the indirect validator
  fails and the GL backend can omit texture unit assignments for the glyph atlas.

When updating wgpu, compare the EGL initialization, capability checks and
presentation calls with upstream. Run `scripts/verify-linux-glibc.sh` in the
release verification container before dropping the override.
