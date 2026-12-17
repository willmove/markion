# Reproducing the macOS phase 5 runs

Use a new temporary directory and synthetic files. Give only the driver the macOS
permissions it needs to activate and send keys to the test window. Start with ABC
and Simplified Pinyin on Control-Space. Leave the foreground window alone during
each run. The driver changes input sources and temporarily replaces the pasteboard
during the paste case. Restore the original input source afterwards. Do not run
alongside another interactive session or a build.

Run from the repository root with the phase 5 tools present. Resolve BASE to
386d23f and HEAD to the candidate being measured. Use the **same** probe revision
for both builds. These commands expect the pinned Rust version, a populated Cargo
cache, Xcode, Python 3, and the macOS footprint tool.

```sh
set -eu
export MARKION_PROBE_FOCUS=1
T=$(mktemp -d)
python3 scripts/phase4/fixtures.py "$T/fixture"
swiftc -O -parse-as-library scripts/phase5/display.swift -o "$T/display"
swiftc scripts/phase4/macos.swift -o "$T/probe"
clang -O2 -Wall scripts/phase5/private.c -o "$T/private"
mkdir "$T/raw"
for label in base after; do
    ref=386d23f
    if [ "$label" = after ]; then ref=HEAD; fi
    root="$T/source-$label"
    mkdir "$root"
    git archive "$ref" | tar -x -C "$root"
    cp examples/profile_phase5.rs "$root/examples/"
    (cd "$root" && cargo build --locked --release --example profile_phase5)
    "$root/target/release/examples/profile_phase5" "$T/fixture/mixed-100.md" \
        "$T/fixture/mixed-1024.md" >"$T/raw/$label-model.csv"
    python3 scripts/phase5/instrument.py "$root" \
        --apple "$HOME"/.cargo/registry/src/*/gpui_platform_apple-0.3.0
    (cd "$root" && cargo build --offline --locked --release --bin markion)
    cp "$root/target/release/markion" "$T/$label"
    for task in cycles distinct typing startup display idle; do
        runner=scripts/phase4/macos_runs.py
        if [ "$task" = distinct ]; then runner=scripts/phase5/distinct.py; fi
        if [ "$task" = display ]; then runner=scripts/phase5/display.py; fi
        samples=
        if [ "$task" = startup ]; then samples="--samples 31"; fi
        out="$T/$label-$task"
        caffeinate -di python3 "$runner" "$task" "$T/$label" "$T/probe" \
            "$T/fixture" "$out" $samples
        case "$task" in
            startup|typing) python3 scripts/phase5/collect.py "$out" "$task" \
                >"$T/raw/$label-$task.jsonl" ;;
            *) cp "$out/$task.jsonl" "$T/raw/$label-$task.jsonl" ;;
        esac
    done
done
python3 scripts/phase5/summarize.py "$T/raw" >"$T/summary.csv"
```

Set the Cargo target directory explicitly for installations with a global override.
Never patch the registry. The temporary Apple renderer adds a presented handler
and logs submission (−1), skipped (0) and positive drawable presentation times. The collector joins a painted
edit to the next reported submission before a different document length is
painted. Missing reports remain null. Display timing is an OS measurement, with
no external optical sensor. An iteration zero launch has no cold-cache guarantee.

Check both focus endpoints in every idle interval. If either is wrong, preserve
the rejected file separately, rerun the entire affected pair with `--tabs N`
in a fresh directory, and replace both groups for that tab count before summarizing.
The private resident count is a walk of mapped regions with proc_pidinfo.
It is a snapshot estimate, can race allocation, and does not capture every
driver allocation. Dirty category totals from footprint are reported separately.


The separate `display` run requires Screen Recording access. It observes just
the synthetic window via ScreenCaptureKit and stores pixel change counts, no
screenshots. For each key, use the first complete changed frame whose
WindowServer displayTime follows the render submission and falls within 150 ms
of the key. This measures an observed window update and can include unrelated
animations. It does not identify individual glyphs or panel response times.


For the published comparison the model binaries ran a second time in ABBA order
after the builds completed. The first exploratory runs are retained separately.
Concatenate the two runs per binary, keeping a single header. The first 600
records represent the earlier run and the next 600 the later one. The desktop
matrix can be split by `--sizes` and `--positions` and combined in that order.
Discard a failed key sequence and rerun the complete position. The optional
`MARKION_PROBE_FOCUS` check can reactivate a window before a command. It never
activates during idle sampling or sends keys through a mid-command focus loss.

With one tab count per invocation, set `MARKION_ABORT_IDLE_ON_BLUR=1` to stop
collecting a pair early when a focus sample fails. Save the incomplete rows for
the exclusions log and repeat that tab count in a fresh directory. Never combine
partial time spans to make up five minutes.
