# Native replay comparison

P95 in ms, nearest rank. Input rows combine start, middle and end. Each size and cadence has 306 submitted edits. The detailed reports retain all positions, paint sample counts, callback timings, maxima and runs over 50 ms. Merged input frames contribute one paint. The allowance for input and scroll is the larger of 2 ms and 5% of baseline P95. Menu target is 50 ms. All data uses in-process application callbacks on a native window.

| Sample | base | candidate | latest |
|---|---:|---:|---:|
| 100 KiB single | 34.43 (306) | 34.39 (306) | 34.63 (306) |
| 100 KiB continuous | 33.36 (286) | 33.63 (284) | 33.16 (287) |
| 100 KiB dense | 33.94 (145) | 34.44 (144) | 34.18 (144) |
| 1024 KiB single | 37.87 (306) | 38.01 (306) | 37.98 (306) |
| 1024 KiB continuous | 35.75 (286) | 35.16 (287) | 35.58 (284) |
| 1024 KiB dense | 36.96 (144) | 36.52 (145) | 36.22 (145) |
| context | 46.82 (100) | 47.14 (100) | 46.76 (100) |
| grip | 47.46 (100) | 46.92 (100) | 46.93 (100) |
| quick | 46.50 (100) | 47.07 (100) | 47.07 (100) |
| scroll 12.0 px | 46.97 (901) | 46.91 (900) | 47.12 (901) |
| scroll 64.0 px | 46.84 (901) | 46.85 (901) | 47.08 (900) |

Resident and committed MiB, median / peak sample / last. Six samples spaced five seconds apart. The first row also serves as the single-document idle sample.

| Sample | base | candidate | latest |
|---|---:|---:|---:|
| 1 tabs resident | 167.1 / 167.1 / 167.1 | 166.9 / 166.9 / 166.9 | 166.9 / 166.9 / 166.8 |
| 1 tabs commit | 136.0 / 136.0 / 136.0 | 135.9 / 135.9 / 135.9 | 135.9 / 135.9 / 135.9 |
| 10 tabs resident | 167.9 / 168.0 / 167.9 | 167.7 / 167.8 / 167.7 | 167.7 / 167.7 / 167.7 |
| 10 tabs commit | 137.0 / 137.1 / 137.0 | 136.9 / 137.1 / 136.9 | 136.9 / 136.9 / 136.9 |
| 30 tabs resident | 170.1 / 170.1 / 170.1 | 21.0 / 21.1 / 21.1 | 169.9 / 169.9 / 169.9 |
| 30 tabs commit | 139.6 / 139.6 / 139.6 | 139.6 / 139.6 / 139.6 | 139.6 / 139.6 / 139.6 |

## Repeated image tabs

Separate GPUI test process on Windows. Open the same synthetic 1024 × 768 PNG in a new tab, wait for the ready image, close the tab and drain pending work. Twenty cycles per version. Every open owns one claim and every close releases it. These process counters include the test runner and exclude native GPU allocations. All numbers in MiB.

| Samples | Counter | Sample peak | Last five closes, median | Last close |
|---|---|---:|---:|---:|
| [base](base-images.json) | resident | 27.89 | 27.88 | 27.89 |
| [base](base-images.json) | commit | 9.35 | 9.34 | 9.35 |
| [latest](latest-images.json) | resident | 27.92 | 27.92 | 27.92 |
| [latest](latest-images.json) | commit | 9.37 | 9.37 | 9.37 |
