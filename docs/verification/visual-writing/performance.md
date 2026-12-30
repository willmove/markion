# Native replay comparison

P95 in ms, nearest rank. Input rows combine start, middle and end. Each size and cadence has 306 submitted edits. The detailed reports retain all positions, paint sample counts, callback timings, maxima and runs over 50 ms. Merged input frames contribute one paint. The allowance for input and scroll is the larger of 2 ms and 5% of baseline P95. Menu target is 50 ms. All data uses in-process application callbacks on a native window.

| Sample | focus-base | focus-after | focus-repeat |
|---|---:|---:|---:|
| 100 KiB single | 34.34 (306) | 20.08 (306) | 20.36 (306) |
| 100 KiB continuous | 33.35 (285) | 18.10 (306) | 19.64 (306) |
| 100 KiB dense | 34.14 (144) | 20.11 (257) | 20.30 (261) |
| 1024 KiB single | 38.63 (306) | 21.53 (306) | 23.30 (306) |
| 1024 KiB continuous | 35.58 (285) | 19.29 (306) | 20.23 (306) |
| 1024 KiB dense | 36.99 (144) | 20.92 (265) | 20.90 (274) |
| context | 46.80 (100) | 31.27 (100) | 31.13 (100) |
| grip | 46.81 (100) | 31.79 (100) | 31.80 (100) |
| quick | 46.96 (100) | 31.53 (100) | 31.97 (100) |
| scroll 12.0 px | 47.00 (900) | 31.62 (1607) | 31.48 (1603) |
| scroll 64.0 px | 46.90 (900) | 31.57 (1602) | 31.41 (1621) |

Resident and committed MiB, median / peak sample / last. Six samples spaced five seconds apart. The first row also serves as the single-document idle sample.

| Sample | focus-base | focus-after | focus-repeat |
|---|---:|---:|---:|
| 1 tabs resident | 166.6 / 166.7 / 166.6 | 167.2 / 167.3 / 167.2 | 168.4 / 168.4 / 168.4 |
| 1 tabs commit | 135.8 / 135.8 / 135.8 | 136.4 / 136.5 / 136.4 | 137.5 / 137.5 / 137.5 |
| 10 tabs resident | 167.6 / 167.6 / 167.6 | 21.1 / 21.2 / 21.2 | 169.4 / 169.4 / 21.6 |
| 10 tabs commit | 136.9 / 137.0 / 137.0 | 137.6 / 137.6 / 137.6 | 138.7 / 138.7 / 138.7 |
| 30 tabs resident | 169.9 / 171.5 / 169.9 | 39.3 / 39.3 / 39.3 | 40.2 / 40.3 / 40.3 |
| 30 tabs commit | 139.7 / 141.3 / 139.7 | 140.3 / 140.3 / 140.3 | 141.2 / 141.4 / 141.2 |
