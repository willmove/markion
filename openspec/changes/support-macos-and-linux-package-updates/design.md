# Design — macOS and Linux system-package signed in-app updates

## Context

- `src/app/update.rs` already implements periodic discovery (5h interval via GitHub latest-release API), background staging with SHA-256 tamper checks, explicit "Restart and Update" confirmation, dirty-document gating, and off-render-path execution.
- Currently `update_primary_action_for` restricts `SignedInstall` to `("windows", "x86_64")` and `("linux", "x86_64")` with `$APPIMAGE`. Everything else falls back to `BrowserDownload`.
- `cargo-packager-updater` 0.2.3:
  - Deserializes every entry in `update.json`'s `platforms` map through `UpdateFormat`, which strictly rejects any format other than `"nsis"`, `"wix"`, `"app"`, or `"appimage"`. Adding `"deb"`, `"rpm"`, or `"pacman"` inside `platforms` would break existing v0.6.4 Windows and AppImage clients.
  - Does **not** set `#[serde(deny_unknown_fields)]` on its top-level `InnerRemoteRelease` struct, so an additional top-level `"system_packages"` map in `update.json` is ignored cleanly by existing clients.
  - Its macOS `install_inner` has critical defects: it interpolates paths directly into an AppleScript shell string (quoting hazard), uses non-atomic cross-directory `rename` without restoring backup on rename failure, does not verify `codesign` on the unpacked bundle, does not detect read-only DMGs or App Translocation, and does not relaunch the updated app.
- `minisign-verify` 0.2.5, `base64` 0.22.1, `tempfile` 3.27.0, `sha2` 0.10, `libc` 0.2, and `reqwest` (rustls) via `src/app/network.rs` are already present in `Cargo.lock`.

## Decisions

### 1. Backwards-compatible `update.json` schema

Keep `platforms` strictly compatible with `cargo-packager-updater` 0.2.3 and add `system_packages` at the top level:

```json
{
  "version": "X.Y.Z",
  "notes": "Markion X.Y.Z",
  "pub_date": "2026-11-28T10:00:00Z",
  "platforms": {
    "windows-x86_64": { "url": "...", "signature": "...", "format": "nsis" },
    "linux-x86_64": { "url": "...", "signature": "...", "format": "appimage" },
    "macos-aarch64": { "url": "...", "signature": "...", "format": "app" },
    "macos-x86_64": { "url": "...", "signature": "...", "format": "app" }
  },
  "system_packages": {
    "linux-x86_64-deb": { "url": "...", "signature": "...", "format": "deb" },
    "linux-x86_64-rpm": { "url": "...", "signature": "...", "format": "rpm" },
    "linux-x86_64-pacman": { "url": "...", "signature": "...", "format": "pacman" }
  }
}
```

- Existing v0.6.4 Windows and Linux AppImage clients deserialize `platforms` cleanly (tested directly against `cargo_packager_updater::RemoteRelease` in unit tests).
- Both channels publish self-consistent variants: GitHub Release points all 7 URLs to GitHub Release assets; `mirror-oss` rewrites every URL in both `platforms` and `system_packages` to `${OSS_BASE}/latest/<basename>` while keeping signatures byte-identical.
- Clients always try the Aliyun OSS manifest first and fall back to GitHub; the successful manifest supplies both the package URL and its Minisign signature end to end.

### 2. Direct Minisign verification & shared HTTP runtime for macOS and Linux system packages

Promote `minisign-verify = "0.2.5"`, `base64.workspace = true`, and `tempfile = "3.20"` into root `[dependencies]` (zero new crates in `Cargo.lock`) and add `network::fetch_url_bytes_with_timeout(url, timeout)` in `src/app/network.rs`.

- Windows NSIS and Linux AppImage continue using their proven `cargo-packager-updater` path unchanged.
- macOS `.app.tar.gz` and Linux system packages fetch `update.json` and the target package through `network::fetch_url_bytes_with_timeout` (60s for manifests, 30m for payloads) and verify the exact Minisign signature (`base64`-decoded public key + `base64`-decoded `.sig`, `PublicKey::verify(&bytes, &sig, true)` — identical to `cargo-packager-updater`).
- Verified payloads are staged to private tempfiles with an in-memory SHA-256 digest and re-verified off-thread before installation, preserving the exact Idle -> Checking -> Downloading -> Ready -> Installing state machine.

### 3. Safe macOS `.app` bundle detection, replacement, and relaunch

- **Eligibility**:
  - Embedded `MARKION_UPDATE_PUBLIC_KEY` must be present and architecture must be `aarch64` or `x86_64`.
  - Current executable must resolve to `<bundle>.app/Contents/MacOS/<binary>` (bare dev binaries fall back to browser download).
  - Path must not contain `/AppTranslocation/` and must not sit on a read-only filesystem (`libc::statfs` `MNT_RDONLY`, excluding mounted DMGs).
- **CI packaging (`scripts/build-macos-updater-archive.sh`)**:
  - Packs the already-verified `dist/Markion.app` (Developer ID–signed, hardened runtime, notarized, stapled on release runs) using `COPYFILE_DISABLE=1 tar -C <dir> -czf <out> Markion.app` so AppleDouble `._*` metadata files cannot corrupt `CodeResources`.
  - Round-trip unpacks into a temp directory and verifies `codesign --verify --deep --strict`, `lipo -archs`, `xcrun stapler validate` (on release signing runs), and packaged `assets/marknice-workspace` + `assets/examples`.
- **In-app installation**:
  - Extracts the verified `.app.tar.gz` using `/usr/bin/tar -xzf` into a temporary staging directory (inside `bundle.parent()` when writable so swaps are same-mount atomic renames; otherwise `std::env::temp_dir()`).
  - Validates the extracted `Markion.app` contains `Contents/MacOS/markion` and passes `/usr/bin/codesign --verify --deep --strict` before touching the running bundle.
  - **Writable parent**: same-mount `fs::rename(bundle, backup)` -> `fs::rename(new_app, bundle)` with immediate `fs::rename(backup, bundle)` rollback on error, followed by `/usr/bin/touch <bundle>`.
  - **Protected parent (e.g. non-admin `/Applications`)**: invokes `/usr/bin/osascript - <target> <new> <backup>` using `on run argv` and AppleScript `quoted form of` (zero shell interpolation / injection), moving the old bundle to an adjacent backup, copying the verified bundle with `ditto`, restoring the backup if `ditto` fails, and touching the bundle on success.
  - **Relaunch**: spawns `/usr/bin/open -n <bundle_path>` and calls `cx.quit()`; if `open` fails, keeps Markion running with the localized "Update installed — restart Markion" guidance.

### 4. Safe Linux system-package detection, `pkexec` installation, and relaunch

- **Ownership detection (cached once, never on render path)**:
  - `APPIMAGE` always takes precedence (existing in-place AppImage flow, no root).
  - Otherwise, only when `MARKION_UPDATE_PUBLIC_KEY` is embedded, the executable lives under `/usr/`, and `pkexec` is available on `PATH`, Markion probes package ownership once (memoized in `OnceLock<Option<LinuxPackageManager>>`) with `LC_ALL=C`:
    - `pacman -Qqo <exe>` == `"markion"` (probed first when `<exe>` is `/usr/lib/markion/markion`, plus `pacman` on `PATH`)
    - `dpkg-query -S <exe>` package token == `"markion"` (handles `markion:` and multiarch `markion:amd64:`, plus `apt-get` or `dpkg` on `PATH`)
    - `rpm -qf --qf %{NAME}\n <exe>` == `"markion"` (plus `dnf`, `zypper`, or `rpm` on `PATH`)
  - Extracted tarballs, dev builds, or environments without `pkexec` return `None` and cleanly retain browser download.
- **Staging & `pkexec` execution**:
  - Creates a temporary directory under `/tmp` with mode `0755` and writes the re-verified bytes as `markion-update.<ext>` with mode `0644` so privilege-dropping package managers such as APT's `_apt` user can read the local package while only the owning user and root can write to the directory.
  - Runs `pkexec` with `Stdio::null()` stdin and captured output:
    - DEB: `pkexec apt-get -q -y -o Dpkg::Options::=--force-confdef -o Dpkg::Options::=--force-confold install -- <path>` (fallback: `pkexec dpkg -i -- <path>`)
    - RPM: `pkexec dnf --setopt=localpkg_gpgcheck=0 install -y <path>` (fallbacks: `pkexec zypper --non-interactive install --allow-unsigned-rpm <path>`, then `pkexec rpm -U <path>`)
    - Pacman: `pkexec pacman -U --noconfirm <path>`
  - Exit `126` reports canceled administrator authentication; exit `127` reports unavailable Polkit authorization; other failures include concise command stderr. In all failure cases `update_state.ready` is preserved for retry and the manual-download fallback remains available.
  - Always cleans up the temporary staging directory via `TempDir` drop.
- **Relaunch**:
  - Spawns `/usr/bin/markion` (so Arch/Omarchy retains the Lavapipe recovery launcher wrapper rather than bypassing it via `/usr/lib/markion/markion`), falling back to `current_exe()`, then calls `cx.quit()`. If spawn fails, stays running with the localized manual-restart dialog.
- **Browser fallback mapping**:
  - Confirmed RPM installations map manual-download fallbacks to `_x86_64.rpm`; confirmed DEB and pacman installations map to `_amd64.deb` and `-x86_64.pkg.tar.zst`; unowned non-AppImage Linux launches keep the existing `/etc/os-release` mapping (`arch` -> pacman, otherwise DEB).

## Risks / Trade-offs

- **[Risk] Older clients fail to parse extended `update.json`** -> Mitigated by keeping `platforms` restricted to `cargo-packager-updater`'s valid formats (`nsis`, `appimage`, `app`), placing Linux system packages under top-level `system_packages`, and asserting `serde_json::from_str::<cargo_packager_updater::RemoteRelease>` in unit tests.
- **[Risk] Polkit agent absent on minimal Linux window managers** -> `pkexec` exits 127 cleanly, Markion stays usable with the old version intact, and offers the direct browser download fallback.
- **[Risk] macOS cross-target compilation drift on Linux dev hosts** -> Keep parsing, signature verification, bundle path validation, and AppleScript builder platform-independent (compiled and tested on Linux) and keep `#[cfg(target_os = "macos")]` blocks small and warning-free for CI's `-D warnings` native macOS runners.
- **[Risk] Historical `workflow_dispatch` OSS mirror repair** -> Guard downloads/uploads/checks of newly added `.app.tar.gz` and new `.sig` files when running in `workflow_dispatch` repair mode for older tags, while keeping them strictly required for new `v*` tag releases.
