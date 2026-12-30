# Windows · candidate

All 54 final documents matched exactly. [Raw observations](candidate.json.gz).
Times in ms. A paint sample represents the input attached to that caret paint. Coalesced events do not produce independent frames. The callback column counts every input.

| Case | N | P50 | P95 | Max | >50 ms |
|---|---:|---:|---:|---:|---:|
| 100 KiB start single callback | 102 | 0.07 | 0.19 | 0.30 | 0 |
| 100 KiB start single paint | 102 | 26.40 | 34.39 | 35.31 | 0 |
| 100 KiB start continuous callback | 102 | 0.07 | 0.38 | 0.47 | 0 |
| 100 KiB start continuous paint | 93 | 19.86 | 33.85 | 35.82 | 0 |
| 100 KiB start dense callback | 102 | 0.34 | 0.54 | 1.04 | 0 |
| 100 KiB start dense paint | 48 | 27.00 | 34.18 | 34.47 | 0 |
| 100 KiB middle single callback | 102 | 0.07 | 0.17 | 0.26 | 0 |
| 100 KiB middle single paint | 102 | 26.32 | 34.47 | 35.33 | 0 |
| 100 KiB middle continuous callback | 102 | 0.07 | 0.36 | 0.51 | 0 |
| 100 KiB middle continuous paint | 95 | 17.88 | 33.62 | 36.26 | 0 |
| 100 KiB middle dense callback | 102 | 0.33 | 0.52 | 0.76 | 0 |
| 100 KiB middle dense paint | 48 | 27.09 | 34.77 | 37.30 | 0 |
| 100 KiB end single callback | 102 | 0.06 | 0.14 | 0.17 | 0 |
| 100 KiB end single paint | 102 | 26.24 | 34.25 | 35.61 | 0 |
| 100 KiB end continuous callback | 102 | 0.07 | 0.32 | 0.48 | 0 |
| 100 KiB end continuous paint | 96 | 18.69 | 33.45 | 34.57 | 0 |
| 100 KiB end dense callback | 102 | 0.32 | 0.51 | 0.70 | 0 |
| 100 KiB end dense paint | 48 | 27.15 | 34.44 | 34.65 | 0 |
| 1024 KiB start single callback | 102 | 0.49 | 0.88 | 1.20 | 0 |
| 1024 KiB start single paint | 102 | 30.84 | 38.18 | 39.71 | 0 |
| 1024 KiB start continuous callback | 102 | 0.46 | 3.23 | 3.68 | 0 |
| 1024 KiB start continuous paint | 95 | 21.98 | 35.16 | 38.04 | 0 |
| 1024 KiB start dense callback | 102 | 3.14 | 4.31 | 4.61 | 0 |
| 1024 KiB start dense paint | 48 | 30.62 | 37.33 | 40.33 | 0 |
| 1024 KiB middle single callback | 102 | 0.43 | 0.69 | 1.14 | 0 |
| 1024 KiB middle single paint | 102 | 30.32 | 38.06 | 39.16 | 0 |
| 1024 KiB middle continuous callback | 102 | 0.46 | 3.21 | 4.78 | 0 |
| 1024 KiB middle continuous paint | 96 | 22.10 | 37.30 | 39.83 | 0 |
| 1024 KiB middle dense callback | 102 | 3.18 | 4.44 | 4.79 | 0 |
| 1024 KiB middle dense paint | 48 | 26.93 | 36.23 | 38.86 | 0 |
| 1024 KiB end single callback | 102 | 0.43 | 0.91 | 1.29 | 0 |
| 1024 KiB end single paint | 102 | 30.80 | 37.37 | 39.00 | 0 |
| 1024 KiB end continuous callback | 102 | 0.42 | 3.24 | 4.30 | 0 |
| 1024 KiB end continuous paint | 96 | 23.20 | 35.24 | 39.07 | 0 |
| 1024 KiB end dense callback | 102 | 3.05 | 4.25 | 7.18 | 0 |
| 1024 KiB end dense paint | 49 | 29.01 | 36.52 | 36.96 | 0 |
| context | 100 | 31.67 | 47.14 | 48.26 | 0 |
| grip | 100 | 31.62 | 46.92 | 47.19 | 0 |
| quick | 100 | 31.35 | 47.07 | 48.17 | 0 |
| scroll 12.0 px | 900 | 31.50 | 46.91 | 48.35 | 0 |
| scroll 64.0 px | 901 | 31.50 | 46.85 | 48.39 | 0 |

Peak over six samples at five-second intervals, MiB.

| Tabs | Resident | Commit |
|---|---:|---:|
| 1 | 166.9 | 135.9 |
| 10 | 167.8 | 137.1 |
| 30 | 21.1 | 139.6 |
