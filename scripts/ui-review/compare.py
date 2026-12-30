"""Render the timing tables from the local startup probe and the two window-test replays."""
from collections import defaultdict
import gzip
import json
import math
from statistics import median

from report import OUT, DATA


def write(name, lines):
    (OUT / name).write_text("\n".join(lines)+"\n", encoding="utf-8")


def interaction():
    revision = "final" if (OUT / "final-flows.json").exists() else "candidate"
    tasks = {"read":"Read, return", "copy":"Copy selection", "convert":"Change to H2",
             "table":"Insert table", "find":"Find"}
    lines = ["# Scripted desktop tasks", "",
        "Both revisions used the [same synthetic document](sample.md), a GPUI test window at "
        "1180 × 760 and ten repetitions per task. Durations are medians in milliseconds. "
        "First measures through completion of the first host action and the ensuing test frame. "
        "Total includes the remaining actions and their frames. The test clock measures wall time. "
        "These numbers exclude pointer travel, decision time, native frame pacing and OS input delivery.", "",
        "The scripts invoked the existing mode commands on the baseline and the new direct control handler on the candidate. "
        "Copy starts at the body context menu. Conversion starts at the grip. Table insertion goes through Insert. "
        "Find invokes the shared Find command. Each assertion checks the final mode, exact clipboard text, "
        "heading, new table plus preserved prose or open Find panel as appropriate. The two document changes "
        "also check for one undo entry. A failed assertion counts as a scripted error.", "",
        "| Task | First, old | Total, old | Errors | First, new | Total, new | Errors |",
        "|---|---:|---:|---:|---:|---:|---:|"]
    for task, label in tasks.items():
        cells = [label]
        for name in ["base", revision]:
            rows = [r for r in json.loads((OUT / (name+"-flows.json")).read_bytes()) if r["task"]==task]
            assert len(rows)==10
            cells += [f"{median(r[k] for r in rows)/1000:.2f}" for k in ("first_us","complete_us")]
            cells += [f"{sum(not r['correct'] for r in rows)}/10"]
        lines += ["| " + " | ".join(cells) + " |"]
    lines += ["", "The actionable differences are the visible Read and Return controls, Copy as the first eligible "
              "selection command, H6 on the handle, and Find under Edit. The structural actions still have "
              "a direct entry at the block handle. Converting a paragraph from the text context menu now "
              "requires opening its named submenu.", "",
              "Test automation only. **No human participant sessions were conducted.** "
              "First-click accuracy, human completion time and accidental actions are unmeasured. "
              f"[Baseline samples](base-flows.json) · [Candidate samples]({revision}-flows.json)."]
    if revision == "final":
        lines += ["", "The comparison uses the final reading alignment fix. "
                  "The [earlier candidate samples](candidate-flows.json) are retained separately."]
    write("flows.md",lines)


def startup():
    source = DATA / "startup.json"
    if not source.is_file():
        return
    rows = json.loads(source.read_bytes())
    if len(rows)!=160:
        print(len(rows), "of 160 startup observations")
        return
    (OUT/"startup.json.gz").write_bytes(gzip.compress(source.read_bytes(),mtime=0))
    lines = ["# Startup on Windows", "",
        "The probe sends a single WM_CHAR to the measured process. Each row uses ten "
        "alternating pairs of standard release executables. Fresh starts with a new "
        "profile. Repeat uses a fresh roaming profile with the same local cache. Neither run clears "
        "the OS file or GPU caches. File uses an explicit file argument. Restore includes nine "
        "100 KiB siblings. The large workspace adds 2,000 notes.", "",
        "All times are medians from process launch in ms. Title means first observation of the "
        "expected window title. Sent means the targeted input was posted, with a 50 ms delay for "
        "blank launches only. Edit means the application acknowledged the change through the dirty title. "
        "These are observable startup proxies. The first content pixel and the earliest possible "
        "editable frame are not independently timed.", "",
        "| Scenario | Profile | Old title | Sent | Edit | New title | Sent | Edit | Edit change |",
        "|---|---|---:|---:|---:|---:|---:|---:|---:|"]
    for scenario in ("blank","file","restore-small","restore-large"):
        for phase in ("fresh","repeat"):
            line = [scenario,phase]
            values = []
            for build in ("base.exe","candidate.exe"):
                group = [r for r in rows if r["scenario"]==scenario and r["phase"]==phase and r["binary"]==build]
                assert len(group)==10 and all(r["edit_ms"] is not None for r in group)
                times = [median(r[k] for r in group) for k in ("title_ms","input_ms","edit_ms")]
                line += [f"{t:.2f}" for t in times]
                values.append(times[-1])
            line.append(f"{(values[1]/values[0]-1)*100:+.1f}%")
            lines.append("| " + " | ".join(line) + " |")
    if any("paint_ms" in row for row in rows):
        lines += ["", "## First edit drawn", "",
                  "The optional built-in input profiler records the first caret paint after the posted "
                  "character. Times refer to the application drawing the edited body, measured against "
                  "the launch wall clock. This event can precede polling of the dirty title. It leaves "
                  "initial unedited content and compositor presentation untimed. Missing events stay absent.",
                  "", "| Scenario | Profile | Old N | Old median ms | New N | New median ms |",
                  "|---|---|---:|---:|---:|---:|"]
        for scenario in ("blank", "file", "restore-small", "restore-large"):
            for phase in ("fresh", "repeat"):
                line = [scenario, phase]
                for build in ("base.exe", "candidate.exe"):
                    paints = [r["paint_ms"] for r in rows
                              if r["scenario"] == scenario and r["phase"] == phase
                              and r["binary"] == build and r.get("paint_ms") is not None]
                    line += [str(len(paints)), f"{median(paints):.2f}" if paints else "—"]
                lines.append("| " + " | ".join(line) + " |")
    lines += ["", "[Raw timings](startup.json.gz)", ""]
    sizes = [(DATA / name).stat().st_size for name in ("base.exe", "candidate.exe")]
    lines += [f"Executable sizes were {sizes[0]:,} and {sizes[1]:,} bytes "
              f"({(sizes[1]/sizes[0]-1)*100:+.2f}%)."]
    write("startup.md",lines)


def compare(names):
    lines=["# Native replay comparison", "",
        "P95 in ms, nearest rank. Input rows combine start, middle and end. Each size and cadence "
        "has 306 submitted edits. The detailed reports retain all positions, paint sample counts, "
        "callback timings, maxima and runs over 50 ms. Merged input frames contribute one paint. "
        "The allowance for input and scroll is the larger of 2 ms and 5% of baseline P95. "
        "Menu target is 50 ms. All data uses in-process application callbacks on a native window.", "",
        "| Sample | " + " | ".join(names) + " |", "|---|"+"---:|"*len(names)]
    groups=defaultdict(list)
    memory=defaultdict(list)
    for name in names:
        data=json.loads(gzip.decompress((OUT / f"{name}.json.gz").read_bytes()))
        obs=defaultdict(list)
        for r in data["observations"]:
            if "case" in r:
                label=f'{r["kb"]} KiB {r["case"]}'
                obs[label].extend(p["elapsed_us"] for p in r["paints"] if p["kind"]=="input")
            if "frame_us" in r:
                label=r.get("menu") or f'scroll {r["scroll_px"]} px'
                obs[label].extend(r["frame_us"])
            if "tabs" in r:
                for key,samples in zip(["resident","commit"],zip(*r["resident_commit"])):
                    memory[f'{r["tabs"]} tabs {key}'].append(f"{median(samples)/1048576:.1f} / {max(samples)/1048576:.1f} / {samples[-1]/1048576:.1f}")
        for key,samples in obs.items():
            samples.sort()
            groups[key].append(f"{samples[math.ceil(len(samples)*.95)-1]/1000:.2f} ({len(samples)})" if samples else "missing")
    for key,cells in groups.items():
        lines += ["| "+key+" | "+" | ".join(cells)+" |"]
    lines += ["","Resident and committed MiB, median / peak sample / last. "
              "Six samples spaced five seconds apart. The first row also serves as the single-document idle sample.","",
              "| Sample | " + " | ".join(names) + " |", "|---|"+"---:|"*len(names)]
    lines += ["| "+key+" | "+" | ".join(cells)+" |" for key,cells in memory.items()]
    images = [key for key in ("base", "latest") if (OUT / (key + "-images.json")).exists()]
    if len(images) == 2:
        lines += ["", "## Repeated image tabs", "",
                  "Separate GPUI test process on Windows. Open the same synthetic 1024 × 768 PNG in a new tab, "
                  "wait for the ready image, close the tab and drain pending work. Twenty cycles per version. "
                  "Every open owns one claim and every close releases it. These process counters include "
                  "the test runner and exclude native GPU allocations. All numbers in MiB.", "",
                  "| Samples | Counter | Sample peak | Last five closes, median | Last close |",
                  "|---|---|---:|---:|---:|"]
        for key in images:
            rows = json.loads((OUT / (key + "-images.json")).read_bytes())
            assert len(rows) == 40 and all(r["claims"] == int(r["open"]) for r in rows)
            for counter in ("resident", "commit"):
                after = [r[counter] for r in rows if not r["open"]]
                values = [max(r[counter] for r in rows), median(after[-5:]), after[-1]]
                cells = " | ".join(f"{v / 1048576:.2f}" for v in values)
                lines.append(f"| [{key}]({key}-images.json) | {counter} | {cells} |")
    write("performance.md",lines)


if __name__ == "__main__":
    interaction()
    startup()
    names = [key for key in ("base","candidate","latest") if (OUT / (key+".json.gz")).exists()]
    if len(names)>1:
        compare(names)
