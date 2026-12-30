# Windows desktop review

The [results](../../docs/verification/desktop-ui/README.md) use four Git revisions. The directory names `base`, `candidate`, `latest` and `final` correspond to `c2900bb6`, `f62dadcf`, `a3365bb1` and `10b7a17e`. The startup probe calls the final **standard release** `candidate.exe`. Input, menu and scroll measurements cover the first three revisions. The startup probe and task replay cover the reading alignment fix.

Use an interactive Windows desktop with the Rust toolchain, cached locked dependencies, Git, Python 3.11+ and PowerShell 7. Start in a fresh worktree at the revision containing these scripts. Application launches use temporary profiles. Do not use a real workspace as a replay directory. The report scripts replace the matching files under `docs/verification/desktop-ui`.

## Build the uninstrumented pair first

```powershell
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:PYTHONDONTWRITEBYTECODE = '1'
$review = Join-Path $PWD 'target/review'
New-Item -ItemType Directory -Path $review | Out-Null
$revisions = [ordered]@{base='c2900bb6'; candidate='f62dadcf'; latest='a3365bb1'; final='10b7a17e'}
foreach ($name in $revisions.Keys) {
    $destination = Join-Path $review $name
    New-Item -ItemType Directory -Path $destination | Out-Null
    git archive --format=tar --output="$destination.tar" $revisions[$name]
    tar -xf "$destination.tar" -C $destination
}
$env:CARGO_TARGET_DIR = Join-Path $review 'build'
foreach ($name in 'base', 'final') {
    $file = if ($name -eq 'base') { 'base.exe' } else { 'candidate.exe' }
    cargo build --offline --locked --release --bin markion --manifest-path "$review/$name/Cargo.toml"
    Copy-Item -LiteralPath "$env:CARGO_TARGET_DIR/release/markion.exe" -Destination "$review/$file"
}
Remove-Item Env:CARGO_TARGET_DIR
python scripts/ui-review/measure.py --startup candidate
```

Startup alternates the first binary in each pair. It targets the launched process by HWND and PID, posts a character and ends that isolated process after acknowledgement. Only the repeated local profile is shared within each pair of fresh and repeat launches. File and OS caches remain enabled.

## Replay the synthetic workloads

```powershell
python scripts/ui-review/measure.py base
python scripts/ui-review/measure.py candidate
python scripts/ui-review/measure.py latest
python scripts/ui-review/flows.py
python scripts/ui-review/flows.py --images
python scripts/ui-review/flows.py --final
python scripts/ui-review/report.py base candidate
python scripts/ui-review/report.py base latest
python scripts/ui-review/compare.py
```

`measure.py` replaces the smoke entry only in the exported copies and builds in `target/review/build`. Each native sequence takes about four minutes after compilation. It uses the application's input handler, actual caret paints, requests for a new frame and a synthetic list scroll. It never reads the system clipboard. To repeat a sequence without rebuilding, use `python scripts/ui-review/measure.py repeat --reuse latest` and `python scripts/ui-review/report.py base repeat`. Keep a new output label for each repetition.

`flows.py` adds a disposable GPUI test module to the exports. The test harness uses an in-memory clipboard, an isolated temporary image and a 1180 × 760 test window. Build profiles for the root test binary have optimization and debug symbols disabled. These task timings are comparable only within the scripted experiment. The performance suite uses release binaries.

## Render the gallery and check transparency

Use a separate PowerShell process for the isolated profile. The test writes frames to `target/review/gallery`. Review the images before replacing documentation.

```powershell
$env:APPDATA = Join-Path $PWD 'target/review/fake-profile/roaming'
$env:LOCALAPPDATA = Join-Path $PWD 'target/review/fake-profile/local'
New-Item -ItemType Directory -Path "$env:APPDATA/Markion",$env:LOCALAPPDATA -Force | Out-Null
Set-Content "$env:APPDATA/Markion/config.toml" 'check_for_updates_on_startup = false'
cargo test --offline --locked -p markion --bin markion windows_desktop_review_gallery -- --ignored --test-threads 1
cargo test --offline --locked -p markion --bin markion windows_compact_backdrop_native_alpha -- --ignored --test-threads 1
```

Check the component crate with `cargo check --offline --locked --tests -p markion-ui --target <triple>` for each installed Windows, macOS and Linux target. This step covers the portable crate only.

The application worktree and the measured builds use the same five local GPUI packages. Recheck the source inventory with `python scripts/check-gpui.py` and its isolated failure cases with `python scripts/test-gpui-check.py`.

## Visual writing and scrolling

The [visual writing review](../../docs/verification/visual-writing/README.md) uses the same replay, in a separate pair of exports. Run in a fresh worktree with unused labels. The two ordinary binaries must be copied **before** running `measure.py`, which replaces the test entry point in each disposable export. No monitor settings or OS power limits are changed.

```powershell
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$env:PYTHONDONTWRITEBYTECODE = '1'
$review = Join-Path $PWD 'target/review'
New-Item -ItemType Directory -Path $review -Force | Out-Null
$versions = [ordered]@{'focus-base'='c75e68c5'; 'focus-after'='a81e5790'}
foreach ($name in $versions.Keys) {
    $src = Join-Path $review $name
    New-Item -ItemType Directory -Path $src | Out-Null
    git archive --format=tar --output="$src.tar" $versions[$name]
    tar -xf "$src.tar" -C $src
    cargo build --offline --locked --release --bin markion --manifest-path "$src/Cargo.toml" --target-dir "$review/build"
    Copy-Item -LiteralPath "$review/build/release/markion.exe" -Destination "$review/$name.exe"
}
python scripts/ui-review/measure.py focus-base
python scripts/ui-review/measure.py focus-after
python scripts/ui-review/measure.py focus-repeat --reuse focus-after
python scripts/ui-review/input-trace.py "$review/focus-base.exe" --compare "$review/focus-after.exe"
python scripts/ui-review/writing-report.py focus-base focus-after --repeat focus-repeat
```

The character probe targets only the window owned by its disposable child. It verifies all 34 mutation checkpoints and the last painted byte count on each trial. This is a message-path diagnostic. The replay separately checks the entire final Markdown byte string at all three insertion positions. Reports are written to `docs/verification/visual-writing`.
