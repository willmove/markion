# GitHub Release Process

This runbook is the canonical procedure for publishing a stable Markion release to GitHub. It records the process verified by the v0.1.5 release. A release is complete only after the tag workflow succeeds, all installers are attached, curated release notes are present, and the repository is synchronized with GitHub.

The maintained [release acceptance suite](testing/README.md) is the shared entry point for human and Codex native verification. Its [human guide](testing/human-runbook.md), [Codex guide](testing/codex-runbook.md), fixtures, detailed cases and record templates replace reconstructing a release checklist from historical reports. Delivering the suite does not establish that any release passed it.

## 1. Defaults and prerequisites

- Publish from `main` with a clean worktree and a local branch synchronized with `origin/main`.
- Use the version explicitly requested by the maintainer. If no version is supplied, increment PATCH from the highest stable `vMAJOR.MINOR.PATCH` tag. Do not infer a major, minor, or prerelease version.
- Publish a stable, non-draft Release unless the maintainer explicitly requests a prerelease or draft.
- Write concise final release notes bilingually by default — English first, followed by the corresponding Simplified Chinese version — using the compact template in section 7 unless another language arrangement is requested.
- Preserve public tags. Never delete, force-move, or recreate a published tag without explicit authorization.
- Required tools include Rustup (which selects Rust and Cargo from `rust-toolchain.toml`), Git, GitHub CLI (`gh`), OpenSpec CLI, and an authenticated GitHub account with permission to push and publish Releases.
- Native acceptance material and documentation checks additionally use Python 3.10+ (standard library only); Windows execution uses PowerShell 7 (`pwsh.exe`). Browser, Office, input-method and platform prerequisites are listed in the acceptance matrix.

### Updater signing (Windows NSIS, macOS `.app.tar.gz`, Linux AppImage, Linux DEB/RPM/pacman)

The signed in-app updater uses a dedicated cargo-packager Minisign key. The same keypair signs all ten updatable release packages (Windows x86_64 NSIS installer, macOS `aarch64` and `x64` `.app.tar.gz` archives, Linux x86_64 and ARM64 AppImages, DEBs and RPMs, and Linux x86_64 pacman `.pkg.tar.zst`), and one backwards-compatible `update.json` manifest carries `platforms` (`windows-x86_64`, `linux-x86_64`, `linux-aarch64`, `macos-aarch64`, `macos-x86_64`) plus `system_packages` (`linux-x86_64-deb`, `linux-x86_64-rpm`, `linux-x86_64-pacman`, `linux-aarch64-deb`, `linux-aarch64-rpm`). Generate the production keypair once, outside the repository, and keep an encrypted offline backup:

```bash
cargo install cargo-packager --version 0.11.8 --locked
export CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD='<strong unique password>'
cargo packager signer generate --ci --path markion-updater.key
```

This creates `markion-updater.key` and `markion-updater.key.pub`. Never commit either file. Configure these repository Actions secrets before tagging:

- `CARGO_PACKAGER_SIGN_PRIVATE_KEY`: the complete contents of `markion-updater.key`.
- `CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD`: the key password.
- `CARGO_PACKAGER_SIGN_PUBLIC_KEY`: the complete contents of `markion-updater.key.pub`.

The public key is embedded only in tagged Windows, macOS, and Linux builds. The private key and password are consumed only by the tag-only `prepare-update` job and must never appear in repository files, logs, or workflow artifacts. The existing OSS secrets are also required because the OSS `update.json` variant directs clients to the signed packages under `${OSS_PUBLIC_BASE}/${OSS_PREFIX}/latest/`.

Minisign authenticates updater downloads. It does not replace Windows Authenticode signing, macOS Apple notarization, or Linux distribution GPG signing.

### macOS Developer ID signing and notarization

Tag builds and manual signing rehearsals require `APPLE_SIGNING_IDENTITY`, `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_API_KEY`, `APPLE_API_ISSUER`, and `APPLE_API_PRIVATE_KEY` in GitHub Actions Secrets. Both macOS jobs sign with Developer ID Application and staple Apple notarization tickets to the app and the DMG. Missing secrets, rejected notarization or failed signature verification block publication. Branch and pull request builds use the committed ad-hoc identity. [Signing setup and verification](macos-signing.md).

Treat rotation as a planned migration, not a secret replacement. The current client trusts one key and the workflow verifies that the embedded public key matches the signing private key, so changing both keys in one release would strand existing clients. Before rotating, implement and test a bridge client that trusts both old and new public keys, publish that bridge while signing with the old key, and wait for it to be distributed. Only then sign subsequent releases with the new key, retaining the old key for a documented transition period.

### Aliyun OSS mirror configuration

The `mirror-oss` job uploads the release packages (Windows NSIS installer, Windows portable `.zip`, macOS arm64/x64 DMGs, macOS arm64/x64 `.app.tar.gz` updater archives, Linux DEB, RPM and AppImage for both architectures, x86_64 pacman `.pkg.tar.zst`), all ten updater `.sig` files, the OSS-hosted `update.json`, `packager.toml`, `manifest.json`, and `sha256sums.txt` to `${OSS_PREFIX}/latest/` in `OSS_BUCKET`, then verifies that every mirrored object is publicly reachable with HTTP 200 and that the mirrored `update.json` version matches the tag with every `platforms` and `system_packages` URL on the OSS host. A green mirror job therefore always means the mirror actually serves the release — a lesson learned when a third-party upload action silently no-op'd while reporting success.

Configure these repository secrets with the exact public values; a wrong value fails only at tag time:

- `OSS_ENDPOINT`: a public OSS upload endpoint. The regional endpoint is `oss-cn-heyuan.aliyuncs.com`; for slow overseas-runner routes, an already-enabled `oss-accelerate.aliyuncs.com` endpoint can be used while retaining the regional `OSS_PUBLIC_BASE` download URLs. v0.5.3 switched upload configuration to the existing acceleration endpoint after regional workers stalled. Acceleration incurs additional traffic fees; see [Alibaba Cloud transfer acceleration](https://www.alibabacloud.com/help/en/oss/user-guide/transfer-acceleration). The internal endpoint (`oss-cn-heyuan-internal.aliyuncs.com`) resolves to RFC 6598 CGNAT addresses that GitHub-hosted runners cannot route to, so every upload times out (60s) and fails.
- `OSS_BUCKET`: `marknice` — must match the bucket in `OSS_PUBLIC_BASE`'s hostname (`marknice.oss-cn-heyuan.aliyuncs.com`).
- `OSS_PREFIX`: `markion-releases` — no trailing slash. A trailing slash historically produced double-slash object keys (`markion-releases//latest/...`) that 404'd at the public URLs while the upload job still reported success. The workflow now normalizes the prefix defensively and verifies the result.
- `OSS_PUBLIC_BASE`: `https://marknice.oss-cn-heyuan.aliyuncs.com`.
- `OSS_ACCESS_KEY_ID` / `OSS_ACCESS_KEY_SECRET`: a RAM key with write access to the bucket. Objects inherit the bucket's default object ACL, so the bucket must be configured public-read for the mirror URLs to serve clients.

The upload itself is a direct OSS REST PUT signed with HMAC-SHA1 (curl + openssl, preinstalled on ubuntu runners) — no third-party action, explicit per-file error handling, retries with freshly computed signatures, and a 30s connect / 1800s per-attempt request timeout. A manually dispatched workflow with `mirror_tag=vX.Y.Z` repairs the mirror from an already-published stable release without moving or recreating its public tag. Repairs preserve the original package set, including releases that predate Linux ARM64.

Check the operating context before editing anything:

```bash
gh auth status
gh repo view --json nameWithOwner,defaultBranchRef,url,isPrivate
git fetch --tags origin
git status --short --branch
git tag --sort=-version:refname
git log --oneline --decorate -20
```

Confirm all of the following:

- The repository is `willmove/markion` and the default branch is `main`.
- The worktree has no staged, unstaged, or untracked release-related changes.
- `main` is neither behind nor unexpectedly ahead of `origin/main`. Fast-forward a clean branch when necessary; stop and investigate divergence.
- The intended version does not already exist as a local tag, remote tag, or GitHub Release.
- The latest `main` packaging workflow is successful, or any known failure has been understood before tagging.

Useful collision checks are:

```bash
git tag --list vX.Y.Z
git ls-remote --tags origin vX.Y.Z
gh release view vX.Y.Z
```

`gh release view` is expected to return a not-found error for a new version.

## 2. Build the change summary

Use the previous stable tag as the comparison base. Review the complete commit set and diff, including direct commits that GitHub's generated notes may omit:

```bash
git log --oneline <previous-tag>..HEAD
git diff --stat <previous-tag>..HEAD
git diff <previous-tag>..HEAD
openspec list
```

Read the relevant completed OpenSpec proposals, delta specs, designs, and tasks. Release notes must describe user-visible behavior rather than copying commit subjects or listing internal tooling changes.

Before publication, identify:

- Major user-visible features and improvements.
- Important bug fixes.
- Compatibility, migration, and known limitation information.
- Any platform support or installer changes.
- Verification evidence that can truthfully be reported.

## 3. Synchronize version metadata

Change all Markion-controlled version fields to `X.Y.Z` in one release change:

- `[workspace.package].version` in `Cargo.toml`.
- `[package].version` in `Cargo.toml`.
- Top-level `version` in `packager.toml`.
- All Markion workspace package versions in `Cargo.lock`.

Let Cargo refresh the lockfile instead of blindly replacing every matching version string; third-party packages can legitimately use the old or new version number.

```bash
cargo check --workspace
cargo metadata --no-deps --format-version 1
```

Inspect the metadata output and confirm that every Markion workspace package resolves to `X.Y.Z`.

## 4. Validate before publication

Run the complete workspace suite and inspect the release-only diff:

```bash
cargo test --workspace
cargo run -p wechat-workspace --bin verify-bundle -- assets/marknice-workspace
pwsh -File scripts/verify-examples.ps1
python docs/testing/fixtures/prepare.py check
git diff --check
git status --short --branch
git diff -- Cargo.toml Cargo.lock packager.toml
```

Expected release-only changes are the synchronized version fields. Stop before tagging if tests fail, metadata versions disagree, the diff includes unintended edits, or the target tag/Release collides.

### 4.1 Candidate native acceptance

Before tagging, execute the applicable P0/P1 cases and platform/package variants in [docs/testing](testing/README.md), using candidate packages from the branch packaging workflow where available. Create a fresh isolated run with the [fixture utility](testing/fixtures/README.md) and copy the [release report](testing/templates/release-report.md) and [per-variant results](testing/templates/results.csv). Record the candidate commit, dirty-source diff identity when applicable, package/executable/resource hashes, exact environment and external-tool versions, actual observations, complete-file comparisons, and evidence paths. A development-binary check remains a labeled precheck rather than installed-package acceptance.

Expand each case's cancellation, failure, mode, input-method and platform variants into separate result rows. Keep automated/GPUI/callback-replay evidence separate from OS input, actual browser clipboard, and Word-viewer results. Preserve failed attempts and ignored tests. Missing platforms or unsupported automation gestures remain BLOCKED/SKIP/NOT_RUN, never PASS. Required incomplete rows block ordinary readiness; a maintainer may explicitly authorize a scoped exception for this release with its reason and disclosure, without relabeling the result or inheriting a prior release's exception. P0 failures must be fixed and retested.

Link the report and retained evidence from `docs/verification/release-vX.Y.Z-preflight.md`. Existing [MarkNice browser/WeChat/Word evidence requirements](marknice-workspace-release-evidence.md) remain required, and [DOCX producer qualification](docx-import-compatibility.md) must not be claimed from synthetic fixtures. Signed previous-version upgrade checks that require final tagged metadata remain explicitly pending until step 8; do not change production update endpoints just to manufacture a candidate test.

## 5. Commit, tag, and push

Create one dedicated release commit and an annotated tag:

```bash
git add -- Cargo.toml Cargo.lock packager.toml
git commit -m "Release Markion vX.Y.Z"
git tag -a vX.Y.Z -m "Release Markion vX.Y.Z"
git push origin main vX.Y.Z
```

The push starts two packaging runs, one for `main` and one for the tag. Only the `v*` tag push can publish the GitHub Release. The tag run calls the same quality workflow used for pull requests and checks the exact commit used to build the release. A manually dispatched signing rehearsal builds and verifies packages without publishing. A dispatch with `mirror_tag` repairs the OSS mirror using assets from the existing GitHub Release.

## 6. Monitor the tag workflow

Find the run whose branch is `vX.Y.Z`, then wait for it to finish:

```bash
gh run list --workflow release.yml --limit 10 --json databaseId,headBranch,headSha,event,status,conclusion,createdAt,displayTitle,url
gh run watch <tag-run-id> --exit-status --interval 15
```

All of these jobs must succeed:

- Check tagged commit quality. The shared repository gate runs formatting, Clippy, all workspace tests, pinned MarkNice bundle verification, and strict OpenSpec validation. Both GitHub publication and the tag's OSS mirror upload require this job to succeed.
- Build and package on `windows-latest`.
- Review the per-download byte counts before upload. The 60,000,000-byte target generates a warning. Keep all runtime resources and optimizations. The Windows ZIP uses maximum DEFLATE compression. During Linux packaging, `scripts/compress-linux-deb.sh` replaces the gzip data stream with XZ only after comparing the original control files and uncompressed tar payload and confirming a smaller archive. This runs before installer verification and signing.
- Build and package on `macos-latest` (arm64 native).
- Build and package on `macos-latest` (cross-compiled `x86_64-apple-darwin`). Both tag jobs log `macOS signing mode: developer-id; notarize: true` and verify the Developer ID signatures and stapled notarization tickets on the final DMG and its mounted app before upload.
- The `ubuntu-22.04` and `ubuntu-22.04-arm` runners build native DEBs and AppImages in Ubuntu 20.04 containers. Each builds an RPM from its own DEB payload. `scripts/linux-glibc-231.Dockerfile` and `scripts/build-linux.sh` keep Rust compilation, font tests, cargo-packager's rebuild, library discovery and the private Lavapipe fallback on glibc 2.31. Only the x86_64 job builds and installs the pacman package in a disposable Arch userspace.
- Before upload, a clean Ubuntu 20.04 container installs the DEB with its declared dependencies. `scripts/verify-linux-glibc.sh` checks the DEB dependency on `libc6 (>= 2.31)`, checks the native ELF architecture and scans glibc imports in both packages and the AppImage runtime, then opens a Markdown file as an unprivileged user under Xvfb. Tests cover the system Vulkan loader with a working driver, system OpenGL when Vulkan is absent or incompatible, automatic DEB fallback with both backends unavailable and forced software Vulkan in the AppImage. The check rejects blank windows, lost document arguments, retries when disabled and repeated restarts after failure.
- The same check extracts the original Focal Mesa 20.0 packages into a temporary directory for one standalone X11 test. With Vulkan unavailable, the editor must select llvmpipe and paint text in the document area. The other cases keep the installed graphics stack.
- `scripts/test-linux-file-chooser.sh` runs Open and Open Folder on an isolated session bus without portal activation, then starts a file-only FileChooser v2 service. A scripted Zenity response checks selection, cancellation and the saved workspace. This check requires D-Bus, python3-dbus, python3-gi, Xvfb and xdotool in the verification container.
- Both AppImage smoke jobs require a non-blank window with Xvfb, icewm and `firejail --appimage` without a GPU or system Vulkan driver. ARM64 uses Ubuntu firejail and x86_64 uses the catalog build. Check the screenshots in `appimage-smoke-test-aarch64` and `appimage-smoke-test-x86_64`. Both jobs gate publication and mirroring.
- Sign all ten updatable release packages (Windows NSIS, macOS arm64/x64 `.app.tar.gz`, Linux AppImage, DEB and RPM for both architectures, x86_64 pacman) and build metadata.
- Open the installed app from each final notarized DMG on an Apple Silicon or Intel runner. Both macOS smoke jobs must report a visible window before GitHub or OSS publication.
- Publish GitHub Release.
- Mirror installers to Aliyun OSS.

Each native build also extracts every generated package and verifies its
packaged `assets/marknice-workspace` manifest and the complete `assets/examples`
collection before upload. Every example document and image must match the
checkout; missing or altered files fail package verification. Complete the manual
browser and WeChat matrix in `docs/marknice-workspace-release-evidence.md`; a
release with pending rows is not ready to publish.

After tag artifacts exist, run [P01/P02/P06/P07](testing/cases/platform-release.md) against the actual final packages and link them to the candidate record. Recheck core save, actual IME and table input on the installed final build; a changed binary/resource identity requires the affected cases to be rerun. The current workflow publishes automatically: these final native checks are required before reporting completion, not a claim that CI already pauses for human approval.

If the workflow fails, inspect it with `gh run view <tag-run-id> --log-failed`. Do not report the release as complete. If the public tag already exists, preserve it and either fix forward or ask the maintainer how to proceed. If only `mirror-oss` failed after the GitHub assets were published, fix the cause on `main`, then run `gh workflow run release.yml --ref main -f mirror_tag=vX.Y.Z`; monitor that repair run and verify the public mirror before continuing.

The tag-only `prepare-update` job signs all ten updatable release packages (Windows NSIS, Linux AppImage, macOS arm64/x64 `.app.tar.gz`, Linux DEB, Linux RPM, and Linux pacman `.pkg.tar.zst`) and produces `update.json` with `platforms` entries (`windows-x86_64`, `linux-x86_64`, `linux-aarch64`, `macos-aarch64`, `macos-x86_64`) and `system_packages` entries (`linux-x86_64-deb`, `linux-x86_64-rpm`, `linux-x86_64-pacman`, `linux-aarch64-deb`, `linux-aarch64-rpm`), each naming the GitHub asset as its download URL; that is the manifest the Release attaches. The `mirror-oss` job rewrites every URL across both `platforms` and `system_packages` to the OSS `latest/` object and uploads the result, so each distribution channel serves a self-consistent manifest/package pair with identical signatures. Both `release` and `mirror-oss` depend on that prepared metadata but not on each other, so a GitHub Release failure does not block the mirror and vice versa. The mirror uploads all installers and macOS `.app.tar.gz` updater archives, all ten `.sig` files, the OSS-URL `update.json`, `packager.toml`, a generated `manifest.json`, and `sha256sums.txt` to `${OSS_PREFIX}/latest/`. A signing, publication, or mirror failure is an incomplete release—correct or retry it before reporting completion.

Windows portable `.zip`, Linux `.rpm` and Linux pacman `.pkg.tar.zst` are assembled after `cargo-packager` by `scripts/build-windows-portable.ps1`, `scripts/build-linux-rpm.sh` and `scripts/build-linux-arch.sh`. RPM and pacman reuse the DEB binary and resources and exclude its private Vulkan stack. The pacman builder adds the Arch launcher and Lavapipe dependency, and checks installation with `pacman -U` in an Arch Linux container. It verifies the launcher and checks that the installed app opens an Xvfb window after a Vulkan initialization failure. All three formats also pass `scripts/verify-packaged-workspace.ps1` before upload.

## 7. Curate the release notes

The workflow creates a Release with generated notes. Treat those notes as a seed, not the final description. Replace or expand them using:

```bash
gh release edit vX.Y.Z --title "Markion vX.Y.Z" --notes-file <release-notes-file>
```

For future releases, default to a concise user-facing summary:

- Start each language with one sentence, followed by normally **3–5 combined highlights/fixes**. Use fewer for small patches; group changes by user outcome and omit duplicate points.
- Keep compatibility, downloads and verification to brief lines. Retain English-first/Chinese equivalence and the full tag-to-tag comparison link.
- Put implementation history, benchmark tables, detailed test logs and release retries in linked project-status or verification documents. Review the complete diff, including direct commits, without reproducing the development log.
- Keep migration and actual signing status explicit. For macOS, state that both DMGs are Developer ID signed and notarized, and that users drag Markion to Applications and open it normally. State "no migration required" only after checking persisted formats.
- Summarize verified results and identify unverified/skipped scope honestly. Add detail only when needed for safe upgrading or explicitly requested by the maintainer; essential upgrade and first-launch instructions take precedence over brevity.

Use this compact template, replacing placeholders with the release's actual changes, packages and evidence:

```markdown
# Markion vX.Y.Z

One-sentence summary of the release.

## Changes

- Primary user-visible improvement and its benefit.
- Important reliability or behavior fix.
- Another notable change, if applicable.

**Compatibility:** <Migration status; signing/notarization and essential first-launch instructions.>

**Downloads:** Windows x64 (NSIS/ZIP), macOS arm64/x64 (DMG), Linux ARM64 (DEB/RPM/AppImage) and Linux x86_64 (DEB/RPM/AppImage/pacman `.pkg.tar.zst`). See the attached assets. On Arch/Omarchy, install with `sudo pacman -U <package>`.

**Verification:** <Local and native CI results; any unverified/skipped scope.> [Details](https://github.com/willmove/markion/blob/main/docs/verification/release-vX.Y.Z-preflight.md).

**Full comparison:** https://github.com/willmove/markion/compare/<previous-tag>...vX.Y.Z

---

# Markion vX.Y.Z（中文说明）

一句话版本总结。

## 更新

- 主要的用户可见改进及其效果。
- 重要的可靠性或行为修复。
- 另一项值得关注的变化（如有）。

**兼容性：** <迁移状态、签名/公证状态及必要的首次启动说明。>

**下载：** Windows x64（NSIS/ZIP）、macOS arm64/x64（DMG）、Linux ARM64（DEB/RPM/AppImage）、Linux x86_64（DEB/RPM/AppImage/pacman `.pkg.tar.zst`），见附件。Arch/Omarchy 使用 `sudo pacman -U <软件包>` 安装。

**验证：** <本地与原生 CI 结果，明确未验证/跳过范围。> [详细记录](https://github.com/willmove/markion/blob/main/docs/verification/release-vX.Y.Z-preflight.md)。

**完整变更对比：** https://github.com/willmove/markion/compare/<previous-tag>...vX.Y.Z
```

## 8. Final verification

Inspect the published Release and final repository state:

```bash
gh release view vX.Y.Z --json name,tagName,isDraft,isPrerelease,publishedAt,url,body,assets
git status --short --branch
git log -1 --oneline --decorate
git ls-remote --heads --tags origin main vX.Y.Z
```

Confirm that:

- The title is `Markion vX.Y.Z` and the tag is `vX.Y.Z`.
- The Release is published, not a draft, and not an unintended prerelease.
- The curated notes and full comparison link are present.
- The 13 packages include `markion_X.Y.Z_x64-setup.exe`, `markion_X.Y.Z_x64-portable.zip`, `Markion_X.Y.Z_aarch64.dmg`, `Markion_X.Y.Z_x64.dmg`, `Markion_X.Y.Z_aarch64.app.tar.gz`, `Markion_X.Y.Z_x64.app.tar.gz`, `markion_X.Y.Z_amd64.deb`, `markion_X.Y.Z_x86_64.rpm`, `markion_X.Y.Z_x86_64.AppImage`, `markion_X.Y.Z_arm64.deb`, `markion_X.Y.Z_aarch64.rpm`, `markion_X.Y.Z_aarch64.AppImage`, and `markion-X.Y.Z-1-x86_64.pkg.tar.zst`.
- The assets also include all ten `.sig` files (`x64-setup.exe.sig`, `x86_64.AppImage.sig`, `aarch64.app.tar.gz.sig`, `x64.app.tar.gz.sig`, `amd64.deb.sig`, `x86_64.rpm.sig`, `pkg.tar.zst.sig`, `arm64.deb.sig`, `aarch64.rpm.sig`, `aarch64.AppImage.sig`) and `update.json`. The Release's `update.json` has version `X.Y.Z`, all five `platforms` entries (`windows-x86_64`, `linux-x86_64`, `linux-aarch64`, `macos-aarch64`, `macos-x86_64`), and all five `system_packages` entries (`linux-x86_64-deb`, `linux-x86_64-rpm`, `linux-x86_64-pacman`, `linux-aarch64-deb`, `linux-aarch64-rpm`) pointing at their GitHub Release asset URLs with matching signatures.
- The tag workflow succeeded on all native build jobs, both Linux AppImage and both macOS installed-app smoke jobs, and the publish job.
- Both public macOS DMGs match the SHA-256 digests from their successful native launch jobs and pass `scripts/verify-macos-release.sh` with the matching architecture. Record a browser download and first launch on a Mac with Gatekeeper enabled in the native acceptance report.
- The `prepare-update` and `mirror-oss` jobs succeeded, and the Aliyun OSS path `${OSS_PREFIX}/latest/` contains the installers, both macOS `.app.tar.gz` updater archives, all ten `.sig` files, `update.json`, `packager.toml`, `manifest.json`, and `sha256sums.txt`. The version fields inside both manifests equal `X.Y.Z`, the mirrored `update.json` names the OSS URL for every `platforms` and `system_packages` entry, and both manifests carry identical signature content.
- From a clean Windows x86_64 installation of the previous version, the updater accepts the signature, starts the passive NSIS installer, and refuses to begin while any document is dirty. Manual download remains available when the signed path fails.
- From an installed previous-version macOS `.app` bundle, the updater accepts the Minisign signature and `codesign` verification, replaces `Markion.app` atomically, relaunches the new version, and refuses to begin while any document is dirty.
- Check each Linux architecture separately. For the first ARM64 release, record a clean install and mark the previous-version upgrade unavailable. From a previous-version Linux AppImage (launch it so the AppImage runtime is active), the updater accepts the signature, replaces the `.AppImage` in place, relaunches the new version, and also refuses to begin while any document is dirty. From a previous-version Linux DEB/RPM/pacman installation with `pkexec`, the updater verifies the signature, upgrades via the owning system package manager through PolicyKit, relaunches `/usr/bin/markion`, and preserves manual recovery if authorization is canceled or unavailable.
- Local `main`, `origin/main`, the release commit, and the annotated tag resolve to the intended release state.
- The local worktree is clean.
- The [native acceptance report](testing/templates/release-report.md) identifies both candidate and final tagged artifacts, records actual final-package smoke and previous-version upgrade results, and preserves all outstanding failures, missing environments and any explicitly authorized release-specific exceptions. Historical evidence or a green build does not fill pending native rows.

Only after every check passes should the release be reported as complete, with links to the Release and tag workflow.
