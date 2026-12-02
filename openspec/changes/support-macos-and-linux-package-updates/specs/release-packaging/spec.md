## RENAMED Requirements

- FROM: `### Requirement: Tagged releases SHALL publish authenticated Windows and Linux updater metadata`
- TO: `### Requirement: Tagged releases SHALL publish authenticated cross-platform updater metadata`

## MODIFIED Requirements

### Requirement: Tagged releases SHALL be mirrored to Aliyun OSS
Upon successful completion of the per-platform `build` jobs, including pacman packaging and installation verification, for a `v*` tag, the release workflow SHALL run a `mirror-oss` job that downloads the per-platform packaging artifacts, computes a SHA-256 digest for each installer package and macOS updater archive, generates a `manifest.json` describing the release, and uploads the Windows NSIS installer, Windows portable `.zip`, macOS DMGs, macOS `.app.tar.gz` updater archives, Linux DEB, Linux RPM, Linux AppImage, Linux pacman `.pkg.tar.zst`, all updater `.sig` files, the OSS-hosted `update.json`, `packager.toml`, `manifest.json`, and `sha256sums.txt` to a stable `${OSS_PREFIX}/latest/` path on the configured Aliyun OSS Bucket. The OSS endpoint, Bucket name, AccessKey ID, and AccessKey Secret SHALL come from repository secrets and SHALL NOT appear in the repository, the workflow file, or any OpenSpec artifact. The `mirror-oss` job SHALL depend on the native build jobs, including their pacman packaging and installation verification, and SHALL NOT depend on the `Publish GitHub Release` job; a failure of either job SHALL NOT prevent the other from running. A failure of the `mirror-oss` job SHALL be treated as an incomplete release requiring correction, even if the GitHub Release has already been published. The mirror SHALL overwrite any previous `${OSS_PREFIX}/latest/` objects so that the URL is a stable pointer to the newest release; per-tag history is retained only on GitHub Releases, not on OSS. The mirrored installers and updater archives SHALL be byte-for-byte copies of the GitHub Release assets and SHALL NOT be code-signed or otherwise modified by the mirror step.

#### Scenario: Tagged release mirrors installers, config, and manifest to OSS
- **WHEN** a `v*` tag is pushed and all native build jobs, including pacman packaging and installation verification, succeed
- **THEN** the `mirror-oss` job runs, downloads the packaging artifacts, and uploads the Windows NSIS installer, Windows portable `.zip`, macOS DMGs, macOS `.app.tar.gz` updater archives, Linux DEB, Linux RPM, Linux AppImage, Linux pacman `.pkg.tar.zst`, all updater `.sig` files, the OSS `update.json`, `packager.toml`, `manifest.json`, and `sha256sums.txt` to `${OSS_PREFIX}/latest/` on the configured OSS Bucket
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
- **THEN** the manifest contains the release version (without the leading `v`), the tag name, an ISO-8601 publication timestamp, and a map from platform identifier (`windows-x86_64`, `windows-x86_64-portable`, `macos-aarch64`, `macos-x86_64`, `macos-aarch64-updater`, `macos-x86_64-updater`, `linux-amd64`, `linux-rpm`, `linux-appimage`, `linux-arch-x86_64`) to the package filename
- **AND** the manifest remains available as mirror metadata without being required for the initial in-app update-check verification

#### Scenario: Mirror repair includes the pacman package
- **WHEN** a maintainer repairs the OSS mirror for an existing release that contains a pacman package
- **THEN** the repair downloads, uploads, checksums and verifies that package together with all existing packages and metadata

#### Scenario: Mirror repair remains compatible with historical releases
- **WHEN** a maintainer repairs the OSS mirror for a historical release that lacks newer package or updater archive assets
- **THEN** the repair downloads, uploads, checksums, and verifies the assets that exist on that release without failing on assets introduced by later versions

### Requirement: The app SHALL check GitHub's latest published Release for updates

The application SHALL expose a localized Help → Check for Updates action and SHALL automatically check `https://api.github.com/repos/willmove/markion/releases/latest` at most once per five-hour interval during normal operation, including an overdue check shortly after startup. It SHALL compare the required `v`-prefixed release tag with the running semantic version, persist each check attempt as an RFC 3339 `last_update_check`, tolerate absent, invalid or future timestamps, and prevent concurrent checks, downloads or installations. The legacy `check_for_updates_on_startup` preference SHALL remain readable; when true it SHALL request a startup check even before the normal interval expires. Manual checks SHALL bypass the interval.

On tagged builds with an embedded updater public key, a newer release SHALL be eligible for signed in-app download and installation on:
- Windows x86_64 (NSIS installer),
- macOS `aarch64` and `x86_64` when launched from an updatable `.app` bundle (excluding non-bundle binaries, App Translocation paths, and read-only volumes such as mounted DMGs),
- Linux x86_64 AppImage launches (`APPIMAGE` set), and
- Linux x86_64 system-package installations owned by `markion` in `dpkg`, `rpm`, or `pacman` when `pkexec` and a supported system package installer are available.

On eligible installations, a newer release SHALL be downloaded and authenticated automatically when `automatically_download_updates` is true (default true); otherwise the application SHALL ask before downloading. The signed updater SHALL try the Aliyun OSS `update.json` first, then GitHub, and use the successful manifest's package URL and signature end to end. The manifest version SHALL match the discovered GitHub release. A downloaded package SHALL be verified with the configured Minisign key before becoming ready. Downloading SHALL NOT install, replace application files, quit or restart Markion. A ready package SHALL remain available for the current session without repeated downloading and SHALL be checked for tampering before installation.

When ready, the application SHALL offer localized Restart and Update and Later actions. Later SHALL preserve the ready package; Help → Check for Updates SHALL offer it again. Installation SHALL require explicit user confirmation and SHALL recheck for unsaved documents immediately before handoff. With clean documents:
- Windows SHALL launch the verified passive current-user NSIS installer with relaunch requested, persist session/layout state and quit only after successful handoff.
- macOS SHALL unpack the verified `.app.tar.gz`, verify the unpacked bundle's macOS code signature (`codesign --verify --deep --strict`), atomically replace the running `.app` bundle with rollback (requesting administrator privileges safely when the parent directory is not writable), relaunch the updated bundle, and quit only after replacement and relaunch succeed.
- Linux AppImage SHALL replace the running AppImage safely, relaunch it and quit only after successful replacement and relaunch. Failed replacement SHALL leave the old AppImage runnable.
- Linux DEB, RPM, and pacman installations SHALL invoke the owning system package manager through `pkexec` on the verified package, remove temporary staging files, relaunch `/usr/bin/markion` (falling back to the current executable path), and quit only after installation and relaunch succeed. Canceled or failed authorization SHALL leave the running installation unchanged and retain manual recovery.

On unsupported architectures, keyless builds, non-updatable macOS launches (read-only DMG, App Translocation, or bare binary), or non-AppImage Linux launches without an owning system package and `pkexec`, a newer-release notification SHALL retain the matching platform asset browser-download action (or Release-page fallback), without automatic browser opening or unsigned self-installation. Manual checks SHALL report current-version and error results with an actionable browser fallback. Routine background current-version and discovery failures SHALL remain silent; automatic download failures SHALL retain manual recovery without repeated modal interruption. Network, verification, package-ownership probing, and installation I/O SHALL run off the render path and SHALL NOT recompute version-cached Markdown state.

On Linux x86_64 browser-download paths, an AppImage launch SHALL retain the AppImage asset, and a confirmed RPM installation SHALL offer the `.rpm` asset. For other non-AppImage launches, the offered asset SHALL follow the distribution family read from `/etc/os-release`: if `ID` or a space-separated `ID_LIKE` token equals `arch`, offer the pacman `.pkg.tar.zst` package; otherwise offer `.deb`, including absent or unparseable os-release.

#### Scenario: User invokes Check for Updates and a newer version is available
- **WHEN** a newer release is discovered on a supported signed-update installation with automatic downloads enabled
- **THEN** Markion downloads and verifies it without asking first, including while documents are dirty
- **AND** no installer, privilege prompt, or restart begins before explicit confirmation

#### Scenario: User chooses the download fallback
- **WHEN** a newer release is found on an installation without signed self-update support (such as a keyless build, a macOS app launched directly from a read-only DMG or App Translocation, or a Linux launch without AppImage or an owning package manager with `pkexec`)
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
- **WHEN** manifest versions disagree, signature verification fails, the staged package changes, macOS code-signature verification fails, `pkexec` authorization is canceled or unavailable, or installation cannot complete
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

#### Scenario: macOS bundle updates itself in place
- **WHEN** the user confirms a ready macOS update from an installed `.app` bundle with clean documents
- **THEN** Markion unpacks the verified `.app.tar.gz`, verifies the unpacked bundle's code signature, atomically replaces the installed `.app` (with rollback on error and admin prompt if the parent directory is protected), relaunches the updated app, and quits the old instance
- **AND** a relaunch failure keeps the current process running with manual-restart guidance

#### Scenario: AppImage install updates itself in place
- **WHEN** the user confirms a ready AppImage update with clean documents
- **THEN** Markion replaces the AppImage at its original path, relaunches it and quits the current instance
- **AND** a replacement failure leaves the old AppImage runnable and a relaunch failure keeps the current process running with manual-restart guidance

#### Scenario: Linux DEB, RPM, or pacman installation updates via pkexec
- **WHEN** the user confirms a ready signed update on a Linux x86_64 installation owned by `dpkg`, `rpm`, or `pacman` with `pkexec` available and clean documents
- **THEN** Markion invokes the owning system package manager through `pkexec` on the verified package, cleans up the temporary staging directory, relaunches `/usr/bin/markion`, and quits the old instance
- **AND** canceling the PolicyKit prompt leaves the running installation unchanged and preserves the ready package for retry or manual download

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
- **AND** a confirmed RPM installation is offered the RPM asset
- **AND** a non-AppImage pacman-based system whose os-release ID or ID_LIKE contains arch is offered the pacman `.pkg.tar.zst` asset
- **AND** every other non-AppImage Linux system, including missing or unparseable os-release, is offered the DEB asset
- **AND** the browser opens only after the user chooses Download Update

### Requirement: Tagged releases SHALL publish authenticated cross-platform updater metadata
For every stable `v*` release, the publication pipeline SHALL package each verified macOS `.app` (`aarch64` and `x86_64`) into a `.app.tar.gz` updater archive, create a cargo-packager Minisign signature for all seven updatable packages (Windows x86_64 NSIS installer, Linux x86_64 AppImage, macOS `aarch64` `.app.tar.gz`, macOS `x86_64` `.app.tar.gz`, Linux amd64 DEB, Linux x86_64 RPM, and Linux x86_64 pacman `.pkg.tar.zst`), verify every signature against the public key, and publish a backwards-compatible `update.json` containing the release version, `platforms` entries (`windows-x86_64`, `linux-x86_64`, `macos-aarch64`, `macos-x86_64` with formats `nsis`, `appimage`, `app`), and `system_packages` entries (`linux-x86_64-deb`, `linux-x86_64-rpm`, `linux-x86_64-pacman` with formats `deb`, `rpm`, `pacman`). The updater archives, all `.sig` files, and `update.json` SHALL be attached to the GitHub Release and mirrored beside the installers under the Aliyun OSS `latest/` prefix, with each channel's manifest variant naming the packages hosted on that channel so the manifest, package, and signature stay self-consistent per host. The signing private key and password SHALL come from repository secrets, the corresponding public key SHALL be embedded only in tagged Windows, macOS, and Linux application builds, and no private signing material SHALL be written to repository files or build artifacts. Updater signing SHALL be treated as payload authentication and SHALL NOT be represented as Windows Authenticode signing or Linux package-manager GPG signing.

#### Scenario: Tagged Windows installer receives updater metadata
- **WHEN** a stable `v*` release packages the Windows x86_64 NSIS installer
- **THEN** the pipeline signs that exact installer with the configured updater private key
- **AND** publishes its `.sig` file and an updater-compatible `update.json` to both the GitHub Release and Aliyun OSS
- **AND** each channel's manifest directs Windows x86_64 clients to the signed installer on that same distribution host

#### Scenario: Tagged installers receive updater metadata
- **WHEN** a stable `v*` release completes all native builds
- **THEN** the pipeline packages verified macOS `.app.tar.gz` archives for `aarch64` and `x86_64`, signs all seven updatable packages with the configured updater private key, verifies every `.sig` with `minisign -Vm`, and publishes `update.json` with `platforms` and `system_packages` entries to both GitHub Release and Aliyun OSS
- **AND** `update.json` remains deserializable by existing `cargo-packager-updater` 0.2.3 clients
- **AND** the GitHub manifest variant directs clients to GitHub-hosted packages and the OSS variant to OSS-mirrored packages, with identical signatures in both

#### Scenario: Signing secrets are unavailable
- **WHEN** a tagged release cannot read the updater private key, password, or matching public key from repository secrets
- **THEN** signed update metadata publication fails
- **AND** the release is not reported as complete
- **AND** no placeholder key or unsigned automatic-update manifest is published

#### Scenario: Non-tag builds do not publish updater metadata
- **WHEN** a branch push or pull request runs the native build matrix
- **THEN** application compilation remains valid without signing secrets
- **AND** no updater signature or public update manifest is published

### Requirement: Updater manifest variants SHALL name their own distribution host
For every stable `v*` release, the publication pipeline SHALL produce two updater manifests for the same signed release packages: the manifest attached to the GitHub Release SHALL name the GitHub asset URLs as the download URLs across both `platforms` and `system_packages`, and the manifest mirrored to Aliyun OSS SHALL name the OSS object URLs across both `platforms` and `system_packages`. Both variants SHALL carry the same release `version`, the same `format` values, and byte-identical `signature` content for every entry, because the signed packages are byte-for-byte identical on both hosts. A variant SHALL NOT be published to the other host: the pipeline and the release procedure SHALL verify that every URL in each published manifest names its own distribution host and that both variants report the tag version.

#### Scenario: GitHub Release manifest names the GitHub asset
- **WHEN** the `prepare-update` job publishes updater metadata for a stable `v*` release
- **THEN** every `platforms` and `system_packages` entry in the GitHub Release `update.json` points to its corresponding GitHub Release asset URL
- **AND** each signature matches the `.sig` published beside that asset

#### Scenario: OSS manifest names the OSS object
- **WHEN** the `mirror-oss` job uploads updater metadata for a stable `v*` release
- **THEN** every `platforms` and `system_packages` entry in the mirrored `update.json` points to its corresponding object under the OSS `latest/` prefix
- **AND** every signature is identical to the GitHub manifest's signature

#### Scenario: Variant swap is detected
- **WHEN** either publication target verifies its updater manifest
- **THEN** it confirms the manifest version equals the tag version and every package URL in `platforms` and `system_packages` names that target's own host
- **AND** a mismatch fails the release verification instead of being published
