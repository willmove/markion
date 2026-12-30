# release-packaging Specification

## Purpose
Define how installable Markion releases are produced and distributed: a per-platform native build matrix (Windows/macOS/Linux) driven by GitHub Actions — required because `gpui`'s per-OS GPU backends cannot be cross-compiled — plus the `cargo-packager` installer formats (NSIS, `.app`/`.dmg`, `.deb`/`.AppImage`) and their unsigned-build limitations.

## Requirements

### Requirement: Per-platform native release builds via CI matrix
The project SHALL provide a GitHub Actions workflow that builds a release binary for each supported desktop platform on its native runner. GPUI's platform implementations use Direct3D 11 on Windows, wgpu with Vulkan or OpenGL on Linux under X11 and Wayland, and Metal on macOS. The matrix SHALL cover Windows x86_64, Linux x86_64, and macOS arm64. Each job SHALL produce the binary with `cargo build --release --target <triple>`.

#### Scenario: All three platforms build on every push
- **WHEN** a commit is pushed to `main` or a pull request opens
- **THEN** jobs for Linux, macOS, and Windows compile the release binaries on native runners

#### Scenario: Linux job installs the native dependencies gpui needs
- **WHEN** the Linux build job runs
- **THEN** it installs the native development tools and the Wayland, X11, Vulkan, xkbcommon, fontconfig, GLib, OpenSSL, and ALSA development packages listed in the workflow

#### Scenario: Build caches keep repeat runs affordable
- **WHEN** a subsequent build job runs on the same target
- **THEN** it restores the Cargo registry, Git dependencies, and build caches

### Requirement: Each release build SHALL be packaged into a native installer
After a successful per-platform build, the workflow SHALL use `cargo-packager` (driven by `Packager.toml`) and the existing supplementary package builders to produce the platform-appropriate distributable formats: a Windows NSIS `.exe` installer (current-user install mode) plus a portable `.zip` archive, a macOS `.app` bundle plus `.dmg` disk image, and Linux `.deb`, `.rpm`, `.AppImage`, and pacman `.pkg.tar.zst` packages. The packager config SHALL specify the product name (`Markion`), bundle identifier (`dev.markion.app`), version, category, and generated platform icon files (`assets/markion.ico`, `assets/markion.icns`, and `assets/markion.png`). The Windows portable archive SHALL contain the application binary and the same bundled resource payload as the NSIS install layout under a single top-level folder so extraction does not scatter files. The pacman package SHALL contain the same Linux application and resource payload as the DEB/RPM packages, use the `x86_64` architecture, declare Arch-native runtime dependencies, and be named `markion-<version>-<release>-x86_64.pkg.tar.zst` using the conventional pacman name, version, release and architecture fields.

#### Scenario: Windows job produces an NSIS installer
- **WHEN** the Windows build job packages its binary
- **THEN** it emits a single NSIS `.exe` setup file that installs for the current user (no admin elevation required), creates Start Menu / Desktop shortcuts, and registers an Add/Remove-Programs entry
- **AND** it emits `markion_<version>_x64-portable.zip` containing a top-level portable folder with the application executable and the same resources the installer would place beside it

#### Scenario: macOS job produces an app bundle and disk image
- **WHEN** the macOS build job packages its binary
- **THEN** it emits a `.app` bundle and a `.dmg` disk image, both arm64 (Apple Silicon); the app icon is `assets/markion.icns`

#### Scenario: Linux job produces a deb and an AppImage
- **WHEN** the Linux build job packages its binary and validates the pacman output
- **THEN** it emits a `.deb` package (amd64), an `.rpm` package (x86_64), a portable `.AppImage`, and a `.pkg.tar.zst` package (x86_64)
- **AND** every package uses the generated `assets/markion.png` icon and the `dev.markion.app` desktop entry identifier where the format supports a desktop entry
- **AND** the pacman package can be inspected and installed by Arch Linux tooling without converting a foreign package at install time

### Requirement: Version tags SHALL publish a GitHub Release with all installers
The workflow SHALL include a release job that runs only when a `v*` tag is pushed, downloads all per-platform packaging artifacts, and attaches them to a GitHub Release with auto-generated release notes. Builds on non-tag refs (branch pushes, pull requests) SHALL produce downloadable CI artifacts but SHALL NOT publish a release.

#### Scenario: Pushing a version tag publishes installers
- **WHEN** a tag matching `v*` is pushed
- **THEN** a GitHub Release is created (or updated) for that tag, with every platform's installer attached as downloadable assets and changelog notes generated from commits since the previous tag

#### Scenario: Branch pushes do not publish
- **WHEN** a commit is pushed to `main` or a pull request is opened
- **THEN** the build jobs run and upload artifacts to the workflow run, but no GitHub Release is created

### Requirement: Builds are unsigned and documented as such
The release pipeline SHALL NOT code-sign the macOS or Windows installers (no paid code-signing certificate is provisioned). The project SHALL document that end users will see Gatekeeper (macOS) / SmartScreen (Windows) warnings on first launch and must bypass them manually. macOS builds target arm64 only; Intel Mac users SHALL run via Rosetta. No universal (arm64+x86_64) binary, no notarization, and no auto-update channel are provided.

#### Scenario: Unsigned macOS build warns the user
- **WHEN** a user opens the distributed `.app` on macOS for the first time
- **THEN** Gatekeeper reports an unidentified developer, and the user must right-click → Open (or strip the quarantine attribute) to launch it — this is documented behavior, not a defect

#### Scenario: Unsigned Windows build warns the user
- **WHEN** a user runs the distributed NSIS installer on Windows for the first time
- **THEN** SmartScreen shows a "Windows protected your PC" warning, and the user must choose "More info → Run anyway" — this is documented behavior, not a defect

### Requirement: Release publication SHALL follow a repeatable verified procedure
The project SHALL document and follow a canonical GitHub release procedure that selects a non-conflicting semantic version, synchronizes every repository-controlled version field, validates the workspace, creates a dedicated release commit and annotated version tag, pushes the default branch and tag, monitors the tag-triggered workflow through completion, and verifies the final GitHub Release before reporting success. When the requester does not specify a version, the procedure SHALL default to the next patch version after the highest stable version tag. A public tag SHALL NOT be deleted, force-moved, or recreated without explicit authorization.

#### Scenario: Routine release has no requested version
- **WHEN** a maintainer requests a new release without naming a version
- **THEN** the operator selects the next patch version after the highest stable `vMAJOR.MINOR.PATCH` tag
- **AND** verifies that neither that tag nor its GitHub Release already exists

#### Scenario: Version metadata is synchronized before tagging
- **WHEN** a release version is prepared
- **THEN** the workspace and root package versions in `Cargo.toml`, the packaging version in `packager.toml`, and the affected workspace entries in `Cargo.lock` resolve to the same version
- **AND** `cargo metadata --no-deps` confirms that every Markion workspace package uses that version

#### Scenario: Validation fails before publication
- **WHEN** `cargo test --workspace`, version validation, or release-diff validation fails
- **THEN** no release tag is pushed and the release is not reported as published

#### Scenario: Tag workflow is the publication gate
- **WHEN** the release commit and annotated version tag are pushed
- **THEN** the operator monitors the tag-triggered GitHub Actions run until every required native build, package upload, and release job succeeds
- **AND** verifies the final Release and required assets before reporting completion

#### Scenario: A public tagged release encounters a failure
- **WHEN** publication fails after the version tag is visible on GitHub
- **THEN** the operator reports the failed stage and preserves the public tag unless explicit authorization is given for a destructive correction

### Requirement: Published releases SHALL contain curated release information
The final GitHub Release description SHALL expand or replace auto-generated notes with a structured summary derived from the commits, diff, and completed OpenSpec changes since the previous tag. Unless the requester specifies another language arrangement, the summary SHALL be bilingual: the English summary first, followed by the corresponding Simplified Chinese version, and SHALL cover user-visible highlights and fixes, compatibility or migration information, available platform downloads, verification results, and a full comparison link. The final Release SHALL be a non-draft stable release unless a prerelease was explicitly requested.

Release notes SHALL default to a concise user-facing summary: one opening sentence and normally 3–5 combined highlights/fixes per language, using fewer items for small patches. Compatibility, downloads and verification SHALL use brief lines, and implementation history, benchmark tables, detailed test logs and release-operation records SHALL live in linked documentation. Required migration, first-launch instructions, signing/notarization status and unverified or skipped scope SHALL remain explicit. Extra detail SHALL be limited to what is necessary for safe upgrading or explicitly requested by the maintainer. AGENTS.md and the canonical release-note template SHALL reflect this concise default.

#### Scenario: Generated notes omit direct commits
- **WHEN** GitHub's generated notes mention only merged pull requests or otherwise omit user-visible work
- **THEN** the operator supplements or replaces them with the complete curated summary before reporting the release complete

#### Scenario: Release has no migrations
- **WHEN** a version changes no persisted Markdown, preferences, or workspace data formats
- **THEN** the compatibility section explicitly states that no migration is required
- **AND** retains the documented unsigned-installer warning when applicable

#### Scenario: Final release information is verified
- **WHEN** the tag workflow succeeds
- **THEN** the operator confirms that the Release is neither a draft nor an unintended prerelease
- **AND** confirms that the Windows NSIS installer, Windows portable `.zip`, macOS Apple Silicon DMG, Linux amd64 DEB, Linux x86_64 RPM, Linux x86_64 AppImage, and Linux x86_64 pacman `.pkg.tar.zst` are attached
- **AND** confirms that the curated notes and comparison link are present

#### Scenario: Routine release notes stay brief
- **WHEN** an operator writes notes for a future routine release
- **THEN** each language uses one summary sentence and normally 3–5 combined highlights/fixes, or fewer for a small patch
- **AND** compact compatibility, downloads and verification lines retain the required coverage and comparison link
- **AND** detailed implementation, measurements, test logs and release retries are linked instead of reproduced

#### Scenario: Essential upgrade information needs more space
- **WHEN** brevity would omit a required migration, first-launch instruction, signing/notarization status or unverified/skipped scope
- **THEN** the operator keeps that essential information even if the notes need extra detail

### Requirement: Tagged releases SHALL be mirrored to Aliyun OSS
Upon successful completion of the per-platform `build` jobs, including pacman packaging and installation verification, for a `v*` tag, the release workflow SHALL run a `mirror-oss` job that downloads the per-platform packaging artifacts, computes a SHA-256 digest for each installer package, generates a `manifest.json` describing the release, and uploads the Windows NSIS installer, Windows portable `.zip`, macOS DMGs, Linux DEB, Linux RPM, Linux AppImage, Linux pacman `.pkg.tar.zst`, `packager.toml`, `manifest.json`, and `sha256sums.txt` to a stable `${OSS_PREFIX}/latest/` path on the configured Aliyun OSS Bucket. The OSS endpoint, Bucket name, AccessKey ID, and AccessKey Secret SHALL come from repository secrets and SHALL NOT appear in the repository, the workflow file, or any OpenSpec artifact. The `mirror-oss` job SHALL depend on the native build jobs, including their pacman packaging and installation verification, and SHALL NOT depend on the `Publish GitHub Release` job; a failure of either job SHALL NOT prevent the other from running. A failure of the `mirror-oss` job SHALL be treated as an incomplete release requiring correction, even if the GitHub Release has already been published. The mirror SHALL overwrite any previous `${OSS_PREFIX}/latest/` objects so that the URL is a stable pointer to the newest release; per-tag history is retained only on GitHub Releases, not on OSS. The mirrored installers SHALL be byte-for-byte copies of the GitHub Release assets and SHALL NOT be code-signed or otherwise modified by the mirror step.

#### Scenario: Tagged release mirrors installers, config, and manifest to OSS
- **WHEN** a `v*` tag is pushed and all native build jobs, including pacman packaging and installation verification, succeed
- **THEN** the `mirror-oss` job runs, downloads the packaging artifacts, and uploads the Windows NSIS installer, Windows portable `.zip`, macOS DMGs, Linux DEB, Linux RPM, Linux AppImage, Linux pacman `.pkg.tar.zst`, `packager.toml`, `manifest.json`, and `sha256sums.txt` to `${OSS_PREFIX}/latest/` on the configured OSS Bucket
- **AND** each file's OSS object key preserves its original filename under the `latest/` prefix

#### Scenario: OSS credentials come from secrets, not the repository
- **WHEN** the `mirror-oss` job runs
- **THEN** the OSS endpoint, Bucket, AccessKey ID, and AccessKey Secret are read from repository secrets (`OSS_ENDPOINT`, `OSS_BUCKET`, `OSS_ACCESS_KEY_ID`, `OSS_ACCESS_KEY_SECRET`)
- **AND** the OSS prefix and public base URL are read from repository secrets (`OSS_PREFIX`, `OSS_PUBLIC_BASE`)
- **AND** no OSS credential appears in the repository, the workflow file, or the OpenSpec change

#### Scenario: Branch pushes and pull requests do not mirror to OSS
- **WHEN** a commit is pushed to `main` or a pull request is opened
- **THEN** the build and package jobs run and upload workflow artifacts, but the `mirror-oss` job does not run

#### Scenario: Mirror upload is independent of GitHub Release publication
- **WHEN** the build and package jobs succeed for a `v*` tag
- **THEN** the `mirror-oss` job and the `Publish GitHub Release` job both run, neither depending on the other
- **AND** a failure of one job does not prevent the other from running to completion

#### Scenario: Mirror failure marks the release incomplete
- **WHEN** the `mirror-oss` job fails for a `v*` tag
- **THEN** the operator does not report the release as complete and corrects or retries the mirror upload, even though the GitHub Release may already be published
- **AND** the public version tag is preserved unless explicit authorization is given for a destructive correction

#### Scenario: Manifest describes the mirrored release
- **WHEN** the `mirror-oss` job generates `manifest.json`
- **THEN** the manifest contains the release version (without the leading `v`), the tag name, an ISO-8601 publication timestamp, and a map from platform identifier (`windows-x86_64`, `windows-x86_64-portable`, `macos-aarch64`, `macos-x86_64`, `linux-amd64`, `linux-rpm`, `linux-appimage`, `linux-arch-x86_64`) to the installer package filename
- **AND** the manifest remains available as mirror metadata without being required for the initial in-app update-check verification

#### Scenario: Mirror repair includes the pacman package
- **WHEN** a maintainer repairs the OSS mirror for an existing release that contains a pacman package
- **THEN** the repair downloads, uploads, checksums and verifies that package together with all existing packages and metadata

### Requirement: The app SHALL check GitHub's latest published Release for updates

The application SHALL expose a localized Help → Check for Updates action and SHALL automatically check `https://api.github.com/repos/willmove/markion/releases/latest` at most once per five-hour interval during normal operation, including an overdue check shortly after startup. It SHALL compare the required `v`-prefixed release tag with the running semantic version, persist each check attempt as an RFC 3339 `last_update_check`, tolerate absent, invalid or future timestamps, and prevent concurrent checks, downloads or installations. The legacy `check_for_updates_on_startup` preference SHALL remain readable; when true it SHALL request a startup check even before the normal interval expires. Manual checks SHALL bypass the interval.

On Windows x86_64 with an embedded updater public key and on keyed Linux x86_64 AppImage launches, a newer release SHALL be downloaded and authenticated automatically when `automatically_download_updates` is true (default true). Otherwise the application SHALL ask before downloading. The signed updater SHALL try the Aliyun OSS manifest first, then GitHub, and use the successful manifest's package URL and signature. The manifest version SHALL match the discovered GitHub release. A downloaded package SHALL be verified with the configured Minisign key before becoming ready. Downloading SHALL NOT install, replace application files, quit or restart Markion. A ready package SHALL remain available for the current session without repeated downloading and SHALL be checked for tampering before installation.

When ready, the application SHALL offer localized Restart and Update and Later actions. Later SHALL preserve the ready package; Help → Check for Updates SHALL offer it again. Installation SHALL require explicit user confirmation and SHALL recheck for unsaved documents immediately before handoff. With clean documents, Windows SHALL launch the verified passive current-user NSIS installer with relaunch requested, persist session/layout state and quit only after successful handoff. Linux AppImage SHALL replace the running AppImage safely, relaunch it and quit only after successful replacement and relaunch. Failed AppImage replacement SHALL leave the old AppImage runnable.

On macOS, non-AppImage Linux installations, unsupported architectures or keyless builds, a newer-release notification SHALL retain the matching platform asset browser-download action (or Release-page fallback), without automatic browser opening or unsigned self-installation. Manual checks SHALL report current-version and error results with an actionable browser fallback. Routine background current-version and discovery failures SHALL remain silent; automatic download failures SHALL retain manual recovery without repeated modal interruption. Network, verification and package I/O SHALL run off the render path and SHALL NOT recompute version-cached Markdown state.

On Linux x86_64 browser-download paths, an AppImage launch SHALL retain the AppImage asset. For other launches, the offered asset SHALL follow the distribution family read from `/etc/os-release`: if `ID` or a space-separated `ID_LIKE` token equals `arch`, offer the pacman `.pkg.tar.zst` package; otherwise offer `.deb`, including absent or unparseable os-release. The pacman download SHALL NOT be represented as an authenticated in-app self-update or installed automatically.

#### Scenario: User invokes Check for Updates and a newer version is available
- **WHEN** a newer release is discovered on a supported signed-update installation with automatic downloads enabled
- **THEN** Markion downloads and verifies it without asking first, including while documents are dirty
- **AND** no installer or restart begins before explicit confirmation

#### Scenario: User chooses the download fallback
- **WHEN** a newer release is found on a platform without authenticated self-install support
- **THEN** Markion displays the version and offers Download Update and Later without a raw asset URL
- **AND** only selecting Download Update opens the platform asset or Release page in the browser

#### Scenario: Unsaved documents block automatic installation
- **WHEN** the user confirms Restart and Update with any dirty document
- **THEN** Markion asks the user to save and retry, retains the ready update and leaves all documents unchanged

#### Scenario: User invokes Check for Updates and is up to date
- **WHEN** a manual check finds an equal or older release
- **THEN** Markion displays the localized up-to-date dialog

#### Scenario: Update check fails without crashing
- **WHEN** a manual check cannot fetch or parse the release, its version or matching asset
- **THEN** Markion reports a recoverable error and offers the Release-page download fallback

#### Scenario: Signed installation fails safely
- **WHEN** manifest versions disagree, signature verification fails, the staged package changes, or installation cannot start
- **THEN** no unverified package is executed and Markion remains usable with a manual-download fallback

#### Scenario: Startup check is opt-in and silent unless newer
- **WHEN** Markion restarts less than five hours after a check and the legacy startup override is false
- **THEN** automatic discovery waits for the remaining interval
- **AND** an invalid or future timestamp cannot suppress checks indefinitely

#### Scenario: Update check does not alter cached Markdown state
- **WHEN** discovery, downloading, verification or installation preparation runs
- **THEN** preview blocks, outline, stats, syntax highlighting and cached text handles retain their per-version behavior

#### Scenario: Manifest fetch falls back from OSS to GitHub
- **WHEN** OSS cannot supply a usable manifest
- **THEN** the updater tries the GitHub manifest
- **AND** the package URL and signature come from the manifest that succeeded

#### Scenario: A successful manifest is used end to end on one host
- **WHEN** a manifest endpoint succeeds
- **THEN** its package URL and signature are used together without switching to a failed host

#### Scenario: AppImage install updates itself in place
- **WHEN** the user confirms a ready AppImage update with clean documents
- **THEN** Markion replaces the AppImage at its original path, relaunches it and quits the current instance
- **AND** a replacement failure leaves the old AppImage runnable and a relaunch failure keeps the current process running with manual-restart guidance

#### Scenario: Overdue startup and periodic checks
- **WHEN** no valid recent check exists or the five-hour interval expires while Markion is open
- **THEN** a background check starts and its timestamp is persisted
- **AND** no second check or download overlaps an active update operation

#### Scenario: Automatic downloads disabled
- **WHEN** a newer release is found with automatic downloads disabled
- **THEN** Markion offers a download action and waits for the user to select it
- **AND** changing the preference before discovery completes is honored

#### Scenario: Ready update postponed and resumed
- **WHEN** the user chooses Later after a verified download
- **THEN** editing continues and the ready package remains available for this session
- **AND** the next manual check offers Restart and Update without downloading again

#### Scenario: Windows restart handoff
- **WHEN** the user confirms a ready Windows update and all documents are clean
- **THEN** the authenticated NSIS installer starts in passive mode with relaunch requested
- **AND** Markion persists its session/layout and quits after successful handoff

#### Scenario: Manual current-version and error reporting
- **WHEN** the user invokes Check for Updates and the release is not newer or discovery fails
- **THEN** Markion reports up-to-date status or a recoverable failure with manual-download fallback
- **AND** routine background checks for these same outcomes do not display modal dialogs

#### Scenario: Linux download follows the launch format and distribution family
- **WHEN** a newer release is offered through the Linux x86_64 browser-download path
- **THEN** an AppImage launch is offered the AppImage asset regardless of distribution
- **AND** a non-AppImage pacman-based system whose os-release ID or ID_LIKE contains arch is offered the pacman `.pkg.tar.zst` asset
- **AND** every other non-AppImage Linux system, including missing or unparseable os-release, is offered the DEB asset
- **AND** the browser opens only after the user chooses Download Update

### Requirement: Update dialogs follow the active theme
Markion SHALL display update results, available and ready updates, failures, and installation notices in an in-window dialog that uses the active theme. The dialog SHALL lay out localized text and actions within the viewport, wrap details, and provide scrolling when details exceed the available height. The dialog SHALL accept keyboard and pointer input, restore the previous focus on dismissal, and treat Escape as OK for informational notices and Later when the latter is offered. An update dialog SHALL wait for a visible in-window confirmation to close before taking its place.

#### Scenario: Update results follow the selected theme
- **WHEN** Markion shows an up-to-date or update-ready dialog with a light or dark theme selected
- **THEN** the panel, text, border, and controls use the selected theme
- **AND** the localized details and actions fit inside the dialog

#### Scenario: Long update details remain readable
- **WHEN** localized update details or error text exceed the available width or height
- **THEN** users can read the entire detail by wrapping and scrolling
- **AND** the action buttons remain available

#### Scenario: The user dismisses a ready update
- **WHEN** the user dismisses the ready dialog with Escape or Later
- **THEN** Markion restores the previous focus and keeps the verified package staged

#### Scenario: An update becomes ready during an unsaved-changes confirmation
- **WHEN** the updater tries to present a result while an unsaved-changes confirmation is visible
- **THEN** the confirmation keeps its focus and accepts the user's answer
- **AND** the updater presents its dialog after the confirmation closes if the window is still open

### Requirement: Tagged releases SHALL publish authenticated Windows and Linux updater metadata
For every stable `v*` release, the publication pipeline SHALL create a cargo-packager Minisign signature for the Windows x86_64 NSIS installer and for the Linux x86_64 AppImage, and SHALL publish an updater manifest containing the release version and, per supported signed-update platform (`windows-x86_64`, `linux-x86_64`), the signed package's public download URL, its signature, and its update format (`nsis`, `appimage`). The signatures and updater manifest SHALL be attached to the GitHub Release and mirrored beside the installers under the Aliyun OSS `latest/` prefix, with each channel's manifest variant naming the installers hosted on that channel so the manifest, installer, and signature stay self-consistent per host. The signing private key and password SHALL come from repository secrets, the corresponding public key SHALL be embedded only in tagged Windows and Linux application builds, and no private signing material SHALL be written to repository files or build artifacts. Updater signing SHALL be treated as payload authentication and SHALL NOT be represented as Windows Authenticode signing or Linux package-manager signing.

#### Scenario: Tagged Windows installer receives updater metadata
- **WHEN** a stable `v*` release packages the Windows x86_64 NSIS installer
- **THEN** the pipeline signs that exact installer with the configured updater private key
- **AND** publishes its `.sig` file and an updater-compatible `update.json` to both the GitHub Release and Aliyun OSS
- **AND** each channel's manifest directs Windows x86_64 clients to the signed installer on that same distribution host

#### Scenario: Signing secrets are unavailable
- **WHEN** a tagged release cannot read the updater private key, password, or matching public key from repository secrets
- **THEN** signed update metadata publication fails
- **AND** the release is not reported as complete
- **AND** no placeholder key or unsigned automatic-update manifest is published

#### Scenario: Non-tag builds do not publish updater metadata
- **WHEN** a branch push or pull request runs the native build matrix
- **THEN** application compilation remains valid without signing secrets
- **AND** no updater signature or public update manifest is published

#### Scenario: Tagged installers receive updater metadata
- **WHEN** a stable `v*` release packages the Windows x86_64 NSIS installer and the Linux x86_64 AppImage
- **THEN** the pipeline signs each exact package with the configured updater private key
- **AND** publishes both `.sig` files and an updater-compatible `update.json` carrying both platform entries to the GitHub Release and Aliyun OSS
- **AND** the GitHub manifest variant directs clients to the GitHub-hosted packages and the OSS variant to the OSS-mirrored packages, with identical signatures in both

### Requirement: Packaged local WeChat publishing workspace
Every supported Markion native package SHALL include the complete pinned MarkNice publishing workspace, its locally hosted third-party runtime assets and fonts, a machine-readable provenance manifest, and applicable license notices. Release construction and verification SHALL require neither a sibling MarkNice checkout nor Node.js, SHALL verify that the bundled application shell has no remote runtime dependency, and SHALL fail before publication when required workspace assets are absent, unlisted, or inconsistent with their manifest.

#### Scenario: Native packages contain the workspace
- **WHEN** the Windows NSIS installer, Windows portable `.zip`, macOS Apple Silicon application/DMG, Linux amd64 DEB, Linux x86_64 RPM, Linux x86_64 AppImage, or Linux x86_64 pacman `.pkg.tar.zst` is assembled
- **THEN** the package contains the same required publishing workspace files at the runtime resource location expected by Markion

#### Scenario: Package build is self-contained
- **WHEN** a release package is built from a clean Markion checkout without the sibling MarkNice repository and without Node.js
- **THEN** the checked-in pinned workspace is packaged successfully
- **AND** no build step downloads a MarkNice or CDN runtime asset

#### Scenario: Offline bundle verification succeeds
- **WHEN** the release verification inspects the packaged publishing shell and manifest
- **THEN** every required file is present and matches its recorded identity
- **AND** scripts, styles, fonts, and renderer dependencies resolve to packaged local assets rather than remote URLs

#### Scenario: Incomplete bundle blocks publication
- **WHEN** a required workspace file, provenance entry, or applicable third-party notice is missing or inconsistent
- **THEN** packaging or release verification fails before the release is published

### Requirement: Linux AppImage SHALL start without a host Vulkan driver
The Linux x86_64 AppImage SHALL contain a software Vulkan implementation and a Vulkan loader, built for the same C-library baseline as the application. When the system graphics stack cannot initialize Markion's renderer, the AppImage SHALL retry on the bundled software Vulkan implementation and show a usable main window without user configuration or extra packages.

#### Scenario: Host without any Vulkan driver opens a window
- **WHEN** the AppImage is launched on X11 with the Vulkan backend selected and no host Vulkan driver or GPU
- **THEN** the main Markion window appears and renders its content
- **AND** the diagnostic log records that the bundled software Vulkan driver is in use

#### Scenario: Host without a Vulkan loader still starts
- **WHEN** the AppImage is launched on a host with neither a Vulkan loader nor a Vulkan driver and no usable OpenGL adapter
- **THEN** Markion starts on the bundled loader and software driver and shows its main window

#### Scenario: Bundled stack does not raise the C-library baseline
- **WHEN** the release pipeline assembles the AppImage
- **THEN** no bundled software-Vulkan file requires a newer glibc symbol version than the application binary itself

### Requirement: Hardware Vulkan SHALL stay preferred over the bundled software driver
The AppImage SHALL prefer system adapters on a new configuration and try the bundled software Vulkan renderer at most once after system rendering fails. It MAY reuse a recent successful software configuration in the same environment. Users SHALL be able to force the bundled stack or disable the fallback through a documented environment variable.

#### Scenario: Working GPU driver keeps hardware rendering
- **WHEN** the AppImage starts with a usable system Vulkan or OpenGL adapter on a new configuration
- **THEN** Markion renders through the system graphics stack

#### Scenario: User forces or disables the software fallback
- **WHEN** the AppImage is launched with `MARKION_SOFTWARE_VULKAN=1`
- **THEN** Markion uses the bundled software stack on the first attempt
- **AND** when launched with `MARKION_SOFTWARE_VULKAN=0`, it never retries with another renderer

#### Scenario: Fallback failure is reported, not retried forever
- **WHEN** renderer initialization also fails on the bundled software stack after system options are exhausted
- **THEN** Markion reports the renderer failure with remediation guidance and exits with a non-zero status without restarting again

### Requirement: Release pipeline SHALL verify that the AppImage opens a window without a GPU
Before a Linux AppImage is published, the release workflow SHALL launch it with Xvfb, a window manager, and `firejail --appimage` on Ubuntu 22.04 without a host Vulkan driver. The smoke test SHALL select Vulkan to exercise the bundled fallback and verify that the diagnostic log reports its use and that a visible Markion window appears while the process is running. The AppImage SHALL retain its world-readable permissions and its updater signature SHALL be computed over the final file containing the bundled stack.

#### Scenario: Catalog-equivalent launch succeeds
- **WHEN** the Linux build job has produced the AppImage
- **THEN** the smoke job confirms the use of bundled software Vulkan, finds a visible Markion window, and uploads a non-blank screenshot

#### Scenario: Regression blocks publication
- **WHEN** the launched AppImage exits early, shows no visible window, or does not start with bundled software Vulkan
- **THEN** the smoke job fails and no GitHub Release is published for that run

#### Scenario: Bundling keeps permissions and signatures valid
- **WHEN** the software Vulkan stack is added to the AppImage
- **THEN** AppRun, the application binary and every directory remain world-executable and every file world-readable
- **AND** the tagged-release `.sig` file and `update.json` entry are produced from that final AppImage

### Requirement: Updater manifest variants SHALL name their own distribution host
For every stable `v*` release, the publication pipeline SHALL produce two updater manifests for the same signed Windows installer: the manifest attached to the GitHub Release SHALL name the GitHub asset URL as the installer download URL, and the manifest mirrored to Aliyun OSS SHALL name the OSS object URL. Both variants SHALL carry the same release `version`, the same `format`, and byte-identical installer `signature` content, because the signed installer is byte-for-byte identical on both hosts. A variant SHALL NOT be published to the other host: the pipeline and the release procedure SHALL verify that each published manifest's installer URL names its own distribution host and that both variants report the tag version.

#### Scenario: GitHub Release manifest names the GitHub asset
- **WHEN** the `prepare-update` job publishes updater metadata for a stable `v*` release
- **THEN** the `update.json` attached to the GitHub Release directs Windows x86_64 clients to the NSIS installer asset on the GitHub Release
- **AND** its signature content matches the `.sig` published beside that installer

#### Scenario: OSS manifest names the OSS object
- **WHEN** the `mirror-oss` job uploads updater metadata for a stable `v*` release
- **THEN** the mirrored `update.json` directs Windows x86_64 clients to the NSIS installer under the OSS `latest/` prefix
- **AND** its signature content is identical to the GitHub manifest's signature content

#### Scenario: Variant swap is detected
- **WHEN** either publication target verifies its updater manifest
- **THEN** it confirms the manifest version equals the tag version and the installer URL names that target's own host
- **AND** a mismatch fails the release verification instead of being published

### Requirement: Pacman packages SHALL pass an Arch userspace installation gate
Before a pacman package is published, the release workflow SHALL inspect its metadata and install it with `pacman` in an Arch Linux userspace. The installed executable, desktop entry, icon, examples and MarkNice workspace SHALL match the intended Linux payload. A packaging, dependency-metadata, installation or resource verification failure SHALL block GitHub and OSS publication. This installation gate SHALL NOT be described as an Omarchy desktop interaction test or as package-manager signing.

#### Scenario: Valid package installs on Arch Linux
- **WHEN** the release workflow builds the Linux x86_64 pacman package
- **THEN** Arch Linux tooling validates its name, version, release, architecture and runtime dependencies
- **AND** `pacman` installs the package and the expected executable and resources are present

#### Scenario: Broken pacman package blocks publication
- **WHEN** pacman metadata, installation, architecture or packaged-resource verification fails
- **THEN** the workflow fails and neither GitHub Release publication nor OSS mirroring treats the package as ready

#### Scenario: Omarchy compatibility scope is stated accurately
- **WHEN** release notes or verification records describe Omarchy support
- **THEN** they identify the package as compatible through its Arch package format and dependencies
- **AND** they do not claim a native Omarchy desktop acceptance pass unless that environment was actually tested

### Requirement: Pacman installations recover from Vulkan startup failures
The pacman package SHALL install the Arch Lavapipe software Vulkan dependency and route both the desktop entry and terminal command through the same launcher. By default, the launcher SHALL try the system graphics configuration first. If the renderer fails to initialize or the process segfaults during renderer startup before opening its first window, the launcher SHALL retry once with the Vulkan backend, Lavapipe, and implicit Vulkan layers disabled for that process. The launcher SHALL preserve arguments and respect a user request to force or disable software Vulkan. The Arch packaging gate SHALL verify retry behavior and the installed application's ability to show a window after an initial renderer failure.

#### Scenario: Working hardware opens a window on the first launch
- **WHEN** the system graphics stack opens the first Markion window
- **THEN** the original process continues with its system graphics configuration

#### Scenario: Renderer startup segfaults on a cloud desktop
- **WHEN** the process segfaults during renderer initialization before Markion opens its first window
- **THEN** the launcher starts exactly one retry with the Vulkan backend and Lavapipe, with implicit Vulkan layers disabled
- **AND** the renderer retry receives the original document and command-line arguments

#### Scenario: Renderer startup reports a recoverable error
- **WHEN** Markion reports that its initial renderer cannot start
- **THEN** the installed launcher opens Markion using the software Vulkan driver
- **AND** a failure of the software launch exits without a further retry

#### Scenario: A running application later crashes
- **WHEN** the process crashes after its first window has opened
- **THEN** the launcher preserves the failure status without starting another application process

### Requirement: Desktop packages advertise Markdown document handling
Desktop package metadata SHALL advertise Markion as able to edit Markdown in macOS bundles and handle Markdown in Linux desktop entries. Linux desktop entries SHALL accept multiple paths. Windows SHALL accept all document paths passed by Explorer or an existing user file association.

#### Scenario: Open Markdown from a desktop file manager
- **WHEN** the user selects packaged Markion through Open With
- **THEN** the launcher passes the selected Markdown documents to Markion for its configured external-open routing

### Requirement: Linux packages run on glibc 2.31 desktops
The Linux amd64 DEB and x86_64 AppImage SHALL run on glibc 2.31 without replacing the host C library. Release checks SHALL reject a package that requires newer glibc symbols or ships a replacement glibc.

#### Scenario: Launch on Kylin Desktop V10 SP1 2303
- **WHEN** a user opens a Markdown file with either package in the supported x86_64 Kylin X11 session
- **THEN** a visible editor renders the document and the user can edit and save it with the original Unicode text preserved

#### Scenario: Newer toolchain raises the minimum version
- **WHEN** a packaged executable, library or AppImage runtime requires a glibc version above 2.31
- **THEN** Linux package verification fails before publication

### Requirement: Linux startup on older X11 graphics stacks
On supported X11 desktops the application SHALL prefer usable system graphics. DEB and AppImage launches SHALL recover from an unsupported system renderer through a private software implementation at most once per launch, preserve document arguments and honor explicit software-renderer overrides without changing global graphics settings.

#### Scenario: A system renderer is usable
- **WHEN** a supported system graphics adapter can render the editor
- **THEN** Markion opens the document without forcing the private driver

#### Scenario: Graphics initialization fails
- **WHEN** the default graphics stack cannot initialize and the packaged software implementation is usable
- **THEN** the same launch opens a painted editor with the requested file and records the fallback in diagnostics

#### Scenario: User controls fallback
- **WHEN** the user explicitly forces or disables software Vulkan
- **THEN** the application selects the packaged implementation directly or leaves it disabled respectively
- **AND** failure of the final allowed attempt is reported without a restart loop

### Requirement: Standalone Linux startup on software-only X11 desktops
On X11 desktops with a working Mesa software OpenGL renderer and no compatible XCB surface formats, Markion SHALL display the editor without requiring a hardware GPU or a separately packaged Vulkan driver. This applies to standalone Cargo builds and packaged applications, including Mesa 20.0 desktops that crash with a null native display.

#### Scenario: Kylin cloud desktop without a Vulkan device
- **WHEN** a user runs a locally built Markion with a Markdown file on such a desktop
- **THEN** the document is visible, remains legible after resizing, and can be edited, saved and reopened
- **AND** no system driver changes or environment overrides are required

#### Scenario: Native presentation or explicit backend selection
- **WHEN** a native adapter works or the user has excluded OpenGL
- **THEN** Markion skips the X11 EGL retry
- **AND** the existing package fallback policy still applies

### Requirement: Native Linux ARM64 packages

The release matrix SHALL build and verify Linux ARM64 on native hardware for main, pull requests and release tags. It SHALL produce `markion_<version>_arm64.deb`, `markion_<version>_aarch64.rpm` and `markion_<version>_aarch64.AppImage` with matching package metadata, binaries, desktop entries and offline resources. Existing x86_64 packages including pacman SHALL remain available.

#### Scenario: ARM64 artifacts pass verification
- **WHEN** the ARM64 Linux job packages Markion
- **THEN** the DEB and AppImage open a document on glibc 2.31, including when using native bundled software Vulkan
- **AND** the RPM contains the ARM64 application and resources with system graphics dependencies
- **AND** a wrong architecture, incompatible glibc import, missing resource or failed launch blocks publication

### Requirement: Linux ARM64 distribution and updates

Each new tagged release SHALL sign and verify all three final ARM64 packages and publish them and their signatures on GitHub and the OSS mirror. Both update manifests SHALL include `linux-aarch64` for AppImage and system package keys `linux-aarch64-deb` and `linux-aarch64-rpm` with matching URLs, formats and signatures. Existing architecture keys SHALL retain their meanings.

#### Scenario: ARM64 update or manual download
- **WHEN** an ARM64 AppImage, DEB or RPM installation discovers an update
- **THEN** the eligible signed path and manual download select the matching architecture and format
- **AND** system-package installation requires ownership, available installation tools, explicit confirmation and clean documents
- **AND** a missing ARM64 asset or unsupported package manager never causes installation of an x86_64 package

#### Scenario: Mirror repair for a previous release
- **WHEN** a maintainer mirrors a release that predates ARM64 builds
- **THEN** the repair accepts the original package set without inventing ARM64 entries
- **AND** a new release requires the ARM64 packages, signatures, checksums and verified mirror URLs

### Requirement: Automatic Linux graphics startup

Markion SHALL select a working display and renderer without requiring user configuration on Linux when a supported combination exists. It SHALL prefer usable native adapters by default, respect explicit overrides and require first-frame submission before recording success.

#### Scenario: Broken preferred display
- **WHEN** Wayland is advertised but cannot connect and X11 is available
- **THEN** Markion attempts X11 automatically without changing the desktop session environment

#### Scenario: Hardware or virtual adapter fails
- **WHEN** default initialization fails on a supported desktop
- **THEN** Markion attempts available alternatives including OpenGL and software rendering within a finite plan
- **AND** it honors the software Vulkan override and preserves the original document arguments

#### Scenario: CPU rendering on a virtual desktop
- **WHEN** equally ranked Linux CPU adapters are available for OpenGL and Vulkan
- **THEN** automatic selection tries software OpenGL first and retains software Vulkan as a fallback
- **AND** the package test checks for non-blank document content on Ubuntu 22.04

#### Scenario: Transient or persistent presentation failure
- **WHEN** a surface needs reconfiguration or repeated frame errors occur
- **THEN** transient errors can redraw and persistent failures before presentation allow another candidate
- **AND** device recovery can retain a software backend on a software-only machine

### Requirement: Supervised Linux launch and diagnostics

Linux launches SHALL isolate graphics initialization crashes and hangs, bound each graphics attempt, and stop startup recovery after a successful presentation. They SHALL report failed attempts and support diagnostics without requiring a rendered window.

#### Scenario: Driver terminates or stalls the process
- **WHEN** a graphics attempt crashes or times out before presentation
- **THEN** the supervisor reaps that process before trying another eligible candidate
- **AND** exhaustion reports one final failure and returns nonzero

#### Scenario: An existing session or unrelated failure
- **WHEN** an invocation forwards to another window, is cancelled, fails outside graphics startup or already presented a frame
- **THEN** the launcher does not retry it or replay document requests

#### Scenario: Compatible or changed environment
- **WHEN** a subsequent automatic launch matches a recent successful configuration
- **THEN** that candidate can run first and its failure still permits alternatives
- **AND** changed drivers, stale or invalid cache data and explicit overrides do not force that cached candidate

#### Scenario: Linux verification
- **WHEN** Linux release checks run on x86_64 or ARM64
- **THEN** they exercise automatic recovery and presentation alongside existing package and software driver checks

### Requirement: Ubuntu rendering checks for native Linux packages

Linux build jobs SHALL run automatic rendering checks on Ubuntu 22.04 for the installed DEB and the executables extracted from the RPM and AppImage on the corresponding native architecture.

#### Scenario: Checking the three ARM64 editors
- **WHEN** the native Linux ARM64 build produces all three packages
- **THEN** each packaged editor opens a test document with non-blank X11 content and submits a Wayland frame in a separate session
- **AND** an unsuccessful rendering check fails the build before upload
- **AND** the AppImage launcher still runs separately without a host Vulkan driver

### Requirement: Monitor distribution size without reducing functionality

Native packaging SHALL report the byte size of downloadable application packages and flag downloads above the 60,000,000 byte target for review. Size optimization SHALL retain the application binary, offline assets, licenses, platform dependencies and runtime performance. The target SHALL NOT block a full-featured package.

#### Scenario: Measure a built package
- **WHEN** a native job prepares packages for upload
- **THEN** the build reports per-file sizes and warns if a download exceeds the target

#### Scenario: Compress a distribution archive
- **WHEN** the portable ZIP or Debian package is compressed for distribution
- **THEN** extraction provides the complete original payload without additional startup work
