## 1. Dependencies and shared HTTP helper

- [x] 1.1 Promote already-locked `minisign-verify = "0.2.5"`, `base64.workspace = true`, and `tempfile = "3.20"` into root `[dependencies]` in `Cargo.toml` (keeping `cargo-packager-updater` on Windows + Linux without introducing new crates to `Cargo.lock`)
- [x] 1.2 Add `network::fetch_url_bytes_with_timeout(url: &str, timeout: Duration) -> Result<Vec<u8>>` in `src/app/network.rs` and delegate `fetch_url_bytes` to it

## 2. macOS updater archive packaging and CI workflow

- [x] 2.1 Add `scripts/build-macos-updater-archive.sh` to archive the verified `dist/Markion.app` into `dist/Markion_<version>_<aarch64|x64>.app.tar.gz` (with `COPYFILE_DISABLE=1`) and round-trip verify extraction, `codesign --verify --deep --strict`, executable architecture, notarization staple (when `MACOS_RELEASE_SIGNING=true`), and bundled resources
- [x] 2.2 In `.github/workflows/release.yml`, embed `MARKION_UPDATE_PUBLIC_KEY` for all `v*` tag builds (Windows, Linux, macOS), invoke `scripts/build-macos-updater-archive.sh` on macOS, and upload both `*.dmg` and `*.app.tar.gz` per macOS architecture without colliding `Markion.app` paths
- [x] 2.3 In `prepare-update`, sign and `minisign -Vm` verify all seven updatable packages (NSIS, AppImage, macOS aarch64/x64 `.app.tar.gz`, DEB, RPM, pacman), emit backwards-compatible `update.json` with `platforms` + `system_packages`, and upload all seven `.sig` files + `update.json`
- [x] 2.4 In `mirror-oss`, include `*.app.tar.gz` in `sha256sums.txt`, rewrite every URL across both `platforms` and `system_packages` to the OSS `latest/` host, upload and HTTP-200 verify the macOS `.app.tar.gz` archives, all `.sig` files, and all manifest URLs, and keep historical `workflow_dispatch` mirror repair backwards-compatible

## 3. In-app macOS and Linux system-package signed updates (`src/app/update.rs`)

- [x] 3.1 Extend platform eligibility (`SignedUpdateKind` / `UpdateEnvironment`) to support Windows NSIS, Linux AppImage, Linux DEB/RPM/pacman (cached `OnceLock` ownership detection via `dpkg-query`/`rpm`/`pacman` + `pkexec` + installer presence, off render path), and macOS updatable `.app` bundles (excluding non-bundle dev binaries, App Translocation, and read-only volumes)
- [x] 3.2 Implement cross-platform manifest fetch (OSS-first with GitHub fallback), version matching, payload download via `network::fetch_url_bytes_with_timeout`, and `minisign-verify` signature authentication alongside the existing `cargo-packager-updater` path for Windows NSIS and Linux AppImage
- [x] 3.3 Implement macOS `.app.tar.gz` installation: unpack with `/usr/bin/tar`, validate bundle layout and `/usr/bin/codesign --verify --deep --strict`, swap atomically with rollback (same-mount rename when writable, argument-safe `osascript` `on run argv` + `ditto` with rollback when protected), refresh bundle timestamp, and relaunch via `/usr/bin/open -n` before quitting
- [x] 3.4 Implement Linux DEB/RPM/pacman `pkexec` installation: stage verified bytes in a `0755`/`0644` temporary directory under `/tmp`, run `pkexec` with the owning package manager (`apt-get`/`dpkg`, `dnf`/`zypper`/`rpm`, `pacman`), classify exit 126/127 and command errors cleanly while preserving `ready`, clean up temp staging, and relaunch `/usr/bin/markion` before quitting
- [x] 3.5 Ensure confirmed Linux RPM installations receive `_x86_64.rpm` on manual-download fallbacks while preserving all existing distribution-family and AppImage asset-selection rules

## 4. Tests

- [x] 4.1 Add unit tests covering `SignedUpdateKind` / `UpdateEnvironment` eligibility across Windows, Linux AppImage, Linux DEB/RPM/pacman, macOS installed/translocated/read-only/bare-binary, and keyless builds
- [x] 4.2 Add unit tests proving the extended 4-platform + 3-system-package `update.json` deserializes cleanly into both Markion's manifest parser and `cargo_packager_updater::RemoteRelease` (backwards compatibility)
- [x] 4.3 Add unit tests verifying real Minisign keypair verification (valid signature passes, tampered payload or wrong signature fails), loopback HTTP manifest fallback (OSS -> GitHub) and signed download staging, Linux package-ownership output parsers (`dpkg-query`, `rpm`, `pacman`), `pkexec` argv generation, and macOS bundle-path / AppleScript safety helpers

## 5. Documentation and validation

- [x] 5.1 Update `AGENTS.md`, `packager.toml`, `docs/release-process.md`, `docs/faq.md`, `docs/user-guide.md`, and READMEs (`README.md`, `README.zh-CN.md`, `README.zh-TW.md`, `README.ja.md`, `README.fr.md`, `README.de.md`, `README.es.md`, `README.ko.md`) to accurately document macOS and Linux DEB/RPM/pacman signed in-app updates and release verification steps
- [x] 5.2 Run `cargo fmt --check`, `cargo test --workspace`, `bash -n` on shell scripts, and YAML/Python validation on `.github/workflows/release.yml`, verifying zero warnings under `-D warnings`
