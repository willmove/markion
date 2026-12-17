# Continuous writing on macOS

## Use a separate local app

On this Mac, run `scripts/phase7/build-preview.sh` in the repository. It archives the committed HEAD, uses the [phase-six builder](../phase6/README.md) and gives the copy the name **Markion Writing** and ID `dev.markion.writing`. The default destination is `~/Applications/Markion Phase 7/Markion Writing.app`. An optional first argument selects a new output directory. Existing bundles are never replaced. The app uses its own Markion Writing folders in Library/Application Support, Caches and Logs. Two phase-seven builds still share those folders. Never use a personal profile for a replay.

The local build has an ad-hoc signature, no notarization, no registered document types and no automatic update checks. Explicit saves write real files. Use disposable copies.

## Prepare comparable executables

Use a logged-in, dedicated Mac desktop with the pinned Rust toolchain, Xcode, Python 3.9 or newer and a populated Cargo cache. The measuring app needs permission to receive synthetic events and the runner needs screen capture and Accessibility access. Stop if these are unavailable. Run in the foreground with ABC selected, leave the desktop idle, restore the original input source afterward, and keep the pasteboard unchanged. The matrix never sends a paste command. Manual IME and bulk paste checks additionally require Simplified Pinyin and an expendable pasteboard. Record its digest locally before and after. Do not commit clipboard content or fingerprints.

Run in the repository root. The hooks are applied to disposable archives only. The two releases have identical extra instrumentation. Use a dedicated target directory, no preexisting `MARKION_LOCAL_PREVIEW` and no overriding user preferences.

```bash
set -eu
unset MARKION_LOCAL_PREVIEW
export PYTHONDONTWRITEBYTECODE=1
work=$(mktemp -d)
python3 scripts/phase4/fixtures.py "$work/fixture"
python3 scripts/phase7/prepare.py "$work"
for label in base candidate; do
  ref=ed940ec09a6bda03dd3365b81762332b15aadf66
  if [ "$label" = candidate ]; then ref=2a8d115a1823916256ab3de22d287c9df704380a; fi
  archive="$work/$label-src"
  mkdir "$archive"
  git archive "$ref" | tar -x -C "$archive"
  python3 scripts/phase5/instrument.py "$archive" \
    --apple "$HOME"/.cargo/registry/src/*/gpui_platform_apple-0.3.0
  python3 scripts/phase7/instrument.py "$archive"
  (cd "$archive" && CARGO_TARGET_DIR="$work/opt" cargo build --locked --offline --release --bin markion)
  cp "$work/opt/release/markion" "$work/$label"
done
shasum -a 256 "$work"/base "$work"/candidate "$work"/fixture/mixed-*.md
for stage in idle images fixed fresh; do
  python3 scripts/phase7/matrix.py "$work" "$stage"
done
python3 scripts/phase7/summarize.py "$work"
```

An interrupted case is kept in the work directory. Check the cause before rerunning that stage. Only completed JSONL files are skipped. Preserve incomplete samples separately and report exclusions. The runner uses PID and foreground checks, temporary HOME and XDG paths, and synthetic Markdown files. All byte checks must pass. Read [the inherited capture protocol](../phase5/README.md) before interpreting display times.

## What the observations cover

- Fixed uses 1180 × 760, Paper, English, sidebar hidden, 16 px body, 100% zoom and the same default measure. Fresh omits presentation overrides and retains isolated manual saves. Each fixed cell runs twice with reversed order. Each fresh cell runs once. Which executable goes first alternates by case.
- Each cell includes eight x/backspace pairs with a 150 ms observation window, three groups of 16 x presses with requested 20 ms spacing, then three groups with requested 5 ms spacing. Each physical interval includes event creation and scheduling. See `send_interval_ms`. Pending counts earlier events whose editor handler had not begun at the next send.
- Timestamps are taken after creating the key-down event and immediately before posting. `prepare_ms` reports time spent preparing it separately. Values include an initial sender setup cost in each new helper process. Posting itself, OS delivery and waiting until the editor callback are combined in `delivery_ms`. The earlier pilot counted construction as delivery. Its partial and completed records are in `sender-pilot` and are excluded from paired statistics.
- A key maps to the first subsequent content paint covering its target byte count, the first subsequent Metal submission, then the first changed window sample at or after that submission. Several keys can share observations. Groups end 350 ms after the last key. Missing captures stay null. Relative timestamps in each group are microseconds. P50 and P95 use nearest rank. The interval and first-visible summaries use actual observations.
- The save clock distinguishes command dispatch, the guarded save call, the temporary write, file flush including permissions, atomic replacement, directory sync, handler bookkeeping and driver return. Readback includes key sender overhead and polling. The stages overlap. Tracing itself has cost.
- A 1 MiB start case also scrolls 90 times after typing, jumps to both ends, edits, saves and undoes at each end. Memory is sampled during traversal and at checkpoints. These are sampled lower bounds on peaks. Frame gaps are between changed window samples, including any additional UI change.
- Idle pairs an active window with a separate hidden process of the same build. Each has an isolated profile. Twelve five-second intervals follow warmup. The image driver exercises three independently generated images and diagrams, then waits 30 seconds. See `scripts/phase5/distinct.py`.

To recheck the arithmetic alone, copy the [raw directory](../../docs/verification/continuous-writing-phase7/raw) to an empty folder. Run `python3 scripts/phase7/summarize.py <folder>` without `-O` and compare `summary.csv` with the committed file.

## Additional isolation checks

Use the same work directory, fixtures and release archives as above. Repeat the scroll diagnostic only on a dedicated desktop. Set ABC before starting. This variant has no typing and keeps the original file unchanged.

```bash
python3 scripts/phase7/scroll.py "$work" candidate original > "$work/scroll.csv"
for label in base candidate; do
  archive="$work/$label-src"
  cp scripts/phase7/ranges.rs "$archive/examples/ranges.rs"
  (cd "$archive" && CARGO_TARGET_DIR="$work/opt" cargo build --locked --offline --release --example ranges)
  cp "$work/opt/release/examples/ranges" "$work/range-$label"
done
for label in base candidate; do
  "$work/range-$label" "$work/fixture/mixed-100.md" "$work/fixture/mixed-1024.md" > "$work/ranges-$label.csv"
done
```

To isolate the paint regression, repeat the archive build with label `b85` at `b85fe61`. Run the scroll command with `b85 original nomath nopic plain`. The substitutions replace dollar signs, mask image markers without changing byte counts, or use plain text of a different length. The process samples follow zero, 55, 110 and 165 wheel events plus two seconds at rest. Private process diagnostics can include local paths. Only share numerical summaries.

The model example drops two warmups and retains 20 independent documents of each size. After 96 one-byte insertions and per-version projection, it visits the last 32 blocks twice and the remaining blocks twice. It verifies absolute offsets against the original tail and every source span. This isolates first access under a model-only workload. It cannot attribute all of the first visit time to relocation or predict display latency.
