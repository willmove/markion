## Why

Markion's signed background/in-app updater currently covers only Windows x86_64 NSIS installations and Linux x86_64 AppImage launches. Users on macOS (Apple Silicon and Intel) and Linux system-package installations (`.deb`, `.rpm`, and Arch/Omarchy `.pkg.tar.zst`) still get only a browser-download link and must manually download, mount/unpack, or run package-manager commands on every release.

Both gaps are now ready to close without provisioning any new repository secrets:

1. **macOS**: Earlier update changes intentionally skipped macOS while bundles were ad-hoc signed. Tagged releases now build Developer ID–signed, Apple-notarized, and stapled `Markion.app` bundles for both `aarch64` and `x86_64`. Packaging the verified `.app` into architecture-specific `.app.tar.gz` updater archives and signing them with the existing Minisign updater keypair lets installed macOS apps download, authenticate, replace themselves safely (with rollback and admin authorization when required), and relaunch in place.
2. **Linux DEB / RPM / pacman**: System packages live in root-owned paths (`/usr/bin`, `/usr/lib/markion`, `/usr/share`) and must be upgraded through the host package manager rather than raw binary replacement. Signing the existing `.deb`, `.rpm`, and `.pkg.tar.zst` release artifacts with the same Minisign keypair and invoking the owning system package manager through PolicyKit (`pkexec`) after explicit user confirmation delivers real in-app self-updates while keeping dpkg/RPM/pacman databases intact and requiring zero new GPG or repository secrets.

## What Changes

- **Tagged build public-key embedding**: `.github/workflows/release.yml` embeds `MARKION_UPDATE_PUBLIC_KEY` in tagged builds for **all three platforms** (Windows, Linux, and macOS), while untagged branch/PR and local builds stay keyless and keep the browser fallback.
- **macOS updater archives**: A new `scripts/build-macos-updater-archive.sh` packages each verified `dist/Markion.app` into `Markion_<version>_aarch64.app.tar.gz` or `Markion_<version>_x64.app.tar.gz` and round-trip verifies extraction, executable architecture, `codesign --verify --deep --strict`, notarization staple (on signed releases), and bundled resources. Both `.dmg` and `.app.tar.gz` are uploaded from each macOS build job without path collisions.
- **Signed updater metadata (`update.json` + `.sig` files)**:
  - The tag-only `prepare-update` job signs seven exact release artifacts with the existing `CARGO_PACKAGER_SIGN_*` keypair and verifies every `.sig` with `minisign -Vm`: Windows NSIS `.exe`, Linux `.AppImage`, macOS `aarch64` `.app.tar.gz`, macOS `x64` `.app.tar.gz`, Linux `.deb`, Linux `.rpm`, and Linux `.pkg.tar.zst`.
  - `update.json` adds `macos-aarch64` and `macos-x86_64` (`format: "app"`) under `platforms` (100% compatible with `cargo-packager-updater` 0.2.3) and adds a sibling top-level `system_packages` map (`linux-x86_64-deb`, `linux-x86_64-rpm`, `linux-x86_64-pacman`) that older `cargo-packager-updater` 0.2.3 clients ignore cleanly without deserialization failure.
  - `mirror-oss` uploads the macOS `.app.tar.gz` archives and all seven `.sig` files to Aliyun OSS, rewrites every URL in both `platforms` and `system_packages` to the OSS `latest/` host, includes `.app.tar.gz` in `sha256sums.txt`, verifies reachability and host consistency for all entries, and keeps historical `workflow_dispatch` mirror repair compatible with older releases.
- **In-app macOS signed self-update (`src/app/update.rs`)**:
  - Detects when Markion is running from an updatable `.app` bundle (excluding non-bundle dev binaries, App Translocation paths, and read-only volumes such as mounted DMGs).
  - Fetches `update.json` (OSS first, GitHub fallback), verifies version match and Minisign signature with `minisign-verify`, stages with SHA-256 tamper protection, extracts and validates `codesign --verify --deep --strict` on the new `.app`, atomically swaps the bundle with rollback (falling back to argument-safe `osascript ... with administrator privileges` when parent directory permissions require elevation), and relaunches via `/usr/bin/open -n` before quitting.
- **In-app Linux DEB / RPM / pacman `pkexec` upgrade (`src/app/update.rs`)**:
  - For non-AppImage keyed Linux x86_64 installations under `/usr/`, probes package ownership once (cached via `OnceLock`, never on the render path) using locale-independent queries (`dpkg-query -S`, `rpm -qf --qf '%{NAME}\n'`, `pacman -Qqo`) and verifies `pkexec` and a supported package installer (`apt-get`/`dpkg`, `dnf`/`zypper`/`rpm`, `pacman`) are present.
  - Downloads and Minisign-verifies the matching package from `update.json`'s `system_packages` (OSS first, GitHub fallback), stages with SHA-256 tamper protection, and on explicit user confirmation with clean documents invokes the owning package manager via `pkexec`, cleans up temporary files, relaunches `/usr/bin/markion` (preserving the Arch Lavapipe launcher), and quits.
  - RPM installations also receive `_x86_64.rpm` on manual-download fallbacks, and canceling authorization or missing a Polkit agent fails safely while preserving the ready package and offering manual download.
- **Documentation and release runbook**: Update `AGENTS.md`, `packager.toml`, `docs/release-process.md`, `docs/faq.md`, `docs/user-guide.md`, and the multilingual READMEs to reflect macOS and Linux system-package signed in-app updates alongside their platform constraints.

Non-goals: hosting GPG-signed APT/RPM/Pacman repositories or publishing AUR/Flathub packages (would require new external keys/accounts and remains a complementary future option), Windows portable `.zip` self-replacement, Windows Authenticode signing, silent updates without user restart confirmation, or changing GitHub Releases as the version discovery source of truth.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `release-packaging`: Extend signed in-app updates to macOS `.app` bundles (`aarch64` and `x86_64`) and Linux `pkexec`-managed DEB/RPM/pacman installations, publish macOS `.app.tar.gz` updater archives and Minisign signatures for all seven updatable packages across GitHub Releases and Aliyun OSS, and keep `update.json` backwards-compatible with existing Windows and AppImage clients.

## Impact

- **Code**: `Cargo.toml` (promote already-locked `minisign-verify`, `base64`, and `tempfile` to cross-platform root dependencies; zero new crates added to `Cargo.lock`), `src/app/network.rs` (`fetch_url_bytes_with_timeout`), `src/app/update.rs` (strategy detection, manifest & Minisign verification, macOS bundle install/relaunch, Linux package-manager detection & `pkexec` install/relaunch, comprehensive unit tests).
- **CI & Scripts**: `scripts/build-macos-updater-archive.sh`, `.github/workflows/release.yml` (key embedding, macOS archive build/upload, 7-package `prepare-update` signing/verification/manifest, `mirror-oss` upload/rewrite/verify + historical repair compatibility).
- **Docs**: `AGENTS.md`, `packager.toml`, `docs/release-process.md`, `docs/faq.md`, `docs/user-guide.md`, `README.md`, `README.zh-CN.md`, `README.zh-TW.md`, `README.ja.md`, `README.fr.md`, `README.de.md`, `README.es.md`, `README.ko.md`.
- **Secrets**: None new — reuses the existing `CARGO_PACKAGER_SIGN_*`, `APPLE_*`, and `OSS_*` secrets.
- **Invariants**: No Markdown parsing, visual editing, syntax highlighting, or per-version document caches are touched; update discovery, download, verification, and installation stay off the render path; dirty documents always block installation; workspace members under `crates/*` remain GPUI-free.
