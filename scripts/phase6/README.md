# Compare the writing window on macOS

## Run the local Preview

Run `scripts/phase6/build-preview.sh` from a clean checkout. It builds a native release-mode executable for this Mac and places an ad-hoc signed comparison app in `~/Applications`. Pass a fresh destination directory as the first argument if a bundle already exists. No document types are registered. The script refuses to overwrite a bundle. This is a developer build without notarization or a distribution channel.

The compile-time `MARKION_LOCAL_PREVIEW=1` switch changes the application ID, title, config, logs and recovery directories, skips scheduled update checks and disables signed installation. Runtime environment variables cannot convert an installed Markion into Preview. The explicit check for updates can still show public release information. Keep the usual user account and access controls. Files you open and save are real files. For comparison use copies, avoid external integrations and quit the Preview before replacing it. Inspect its session and any unsaved recovery data before removing its separate folders.

| Purpose | Location |
| --- | --- |
| Preferences, session, external-open registration, themes and Git policy | `~/Library/Application Support/Markion Preview` |
| Recovery | `~/Library/Caches/Markion Preview/recovery` |
| Logs | `~/Library/Logs/Markion Preview` |

## Reproduce the timing distributions

Use a signed-in, dedicated macOS desktop with Xcode, Swift, pinned Rust, Python 3.9 or newer and a populated Cargo cache. Keep only ABC and Simplified Pinyin in the Control-Space cycle and start with ABC. This driver sends keystrokes, temporarily replaces the pasteboard, saves disposable files and observes changed pixels of its own window. It needs Accessibility and screen capture permissions. Leave the desktop idle during each run, restore the original input source afterward, and discard interrupted runs. The startup measurement launches many short-lived processes. Read the [probe protocol](../phase5/README.md) first.

Run from the repository root. No hooks enter a checkout or the production app. The original collection ran each document position separately for fault isolation. The same driver accepts all six positions in one invocation.

```bash
set -eu
export MARKION_PROBE_FOCUS=1 PYTHONDONTWRITEBYTECODE=1
work=$(mktemp -d)
mkdir "$work/raw"
python3 scripts/phase4/fixtures.py "$work/fixture"
swiftc scripts/phase4/macos.swift -o "$work/probe"
swiftc -O -parse-as-library scripts/phase5/display.swift -o "$work/display"
for label in base after; do
  ref=b7e985456e77b1fd358e71e8b68a3620aa1094e2
  if [ "$label" = after ]; then ref=49b231055aa4d373f24363952ac2adda10bbb229; fi
  root="$work/$label-src"
  mkdir "$root"
  git archive "$ref" | tar -x -C "$root"
  python3 scripts/phase5/instrument.py "$root" \
    --apple "$HOME"/.cargo/registry/src/*/gpui_platform_apple-0.3.0
  (cd "$root" && CARGO_TARGET_DIR="$work/target" cargo build --offline --locked --release --bin markion)
  cp "$work/target/release/markion" "$work/$label"
done
for pair in base-typing base-display after-typing after-display base-startup after-startup; do
  label=${pair%-*}
  task=${pair#*-}
  runner=scripts/phase4/macos_runs.py
  samples=30
  if [ "$task" = display ]; then runner=scripts/phase5/display.py; fi
  if [ "$task" = startup ]; then samples=31; fi
  caffeinate -di python3 "$runner" "$task" "$work/$label" "$work/probe" "$work/fixture" "$work/$pair" --samples "$samples"
  if [ "$task" = display ]; then
    cp "$work/$pair/display.jsonl" "$work/raw/$pair.jsonl"
  else
    python3 scripts/phase5/collect.py "$work/$pair" "$task" >"$work/raw/$pair.jsonl"
  fi
done
# Recheck in reverse order, with the identical two executables.
for label in after base; do
  run="$label-repeat-display"
  caffeinate -di python3 scripts/phase5/display.py display "$work/$label" "$work/probe" "$work/fixture" "$work/$run" --samples 30
  cp "$work/$run/display.jsonl" "$work/raw/$run.jsonl"
done
python3 scripts/phase6/summarize.py "$work"
echo "$work/summary.csv"
```

For a calculation-only check, copy the committed `docs/verification/experience-phase6/raw` folder under a temporary directory and pass its parent to `summarize.py`. Compare the resulting CSV byte for byte. Times are milliseconds. Nearest rank uses the observation at one-based position ceil(n × p). Negative changes mean lower latency. The combined display group pools both runs before ranking. Each round is also retained separately. Missing screen evidence fails validation. The initial process launch is separated from 30 warm repetitions. No cache flush is assumed. The 15,000 entries are the background fixture size. Same-window runs also include the small target files.
