# Windows · latest

All 54 final documents matched exactly. [Raw observations](latest.json.gz).
Times in ms. A paint sample represents the input attached to that caret paint. Coalesced events do not produce independent frames. The callback column counts every input.

| Case | N | P50 | P95 | Max | >50 ms |
|---|---:|---:|---:|---:|---:|
| 100 KiB start single callback | 102 | 0.08 | 0.19 | 0.36 | 0 |
| 100 KiB start single paint | 102 | 26.46 | 34.80 | 35.59 | 0 |
| 100 KiB start continuous callback | 102 | 0.08 | 0.44 | 0.61 | 0 |
| 100 KiB start continuous paint | 95 | 19.93 | 33.24 | 35.15 | 0 |
| 100 KiB start dense callback | 102 | 0.35 | 0.58 | 0.64 | 0 |
| 100 KiB start dense paint | 48 | 27.13 | 34.93 | 35.57 | 0 |
| 100 KiB middle single callback | 102 | 0.07 | 0.16 | 0.18 | 0 |
| 100 KiB middle single paint | 102 | 26.75 | 34.41 | 35.24 | 0 |
| 100 KiB middle continuous callback | 102 | 0.06 | 0.31 | 0.64 | 0 |
| 100 KiB middle continuous paint | 96 | 18.55 | 32.83 | 35.36 | 0 |
| 100 KiB middle dense callback | 102 | 0.31 | 0.50 | 0.66 | 0 |
| 100 KiB middle dense paint | 48 | 25.15 | 34.23 | 35.05 | 0 |
| 100 KiB end single callback | 102 | 0.06 | 0.15 | 0.17 | 0 |
| 100 KiB end single paint | 102 | 26.37 | 34.41 | 37.87 | 0 |
| 100 KiB end continuous callback | 102 | 0.06 | 0.31 | 0.48 | 0 |
| 100 KiB end continuous paint | 96 | 18.47 | 33.09 | 34.47 | 0 |
| 100 KiB end dense callback | 102 | 0.30 | 0.53 | 0.57 | 0 |
| 100 KiB end dense paint | 48 | 26.70 | 33.74 | 34.24 | 0 |
| 1024 KiB start single callback | 102 | 0.46 | 0.69 | 0.77 | 0 |
| 1024 KiB start single paint | 102 | 28.56 | 37.70 | 39.14 | 0 |
| 1024 KiB start continuous callback | 102 | 0.45 | 3.33 | 4.72 | 0 |
| 1024 KiB start continuous paint | 94 | 23.65 | 35.96 | 40.70 | 0 |
| 1024 KiB start dense callback | 102 | 3.10 | 4.01 | 4.75 | 0 |
| 1024 KiB start dense paint | 48 | 30.07 | 36.22 | 37.13 | 0 |
| 1024 KiB middle single callback | 102 | 0.44 | 1.05 | 1.25 | 0 |
| 1024 KiB middle single paint | 102 | 30.33 | 38.01 | 42.71 | 0 |
| 1024 KiB middle continuous callback | 102 | 0.43 | 3.16 | 4.07 | 0 |
| 1024 KiB middle continuous paint | 96 | 22.46 | 35.59 | 37.17 | 0 |
| 1024 KiB middle dense callback | 102 | 3.07 | 4.15 | 4.41 | 0 |
| 1024 KiB middle dense paint | 48 | 27.66 | 36.97 | 39.50 | 0 |
| 1024 KiB end single callback | 102 | 0.43 | 0.99 | 1.38 | 0 |
| 1024 KiB end single paint | 102 | 30.60 | 38.01 | 38.79 | 0 |
| 1024 KiB end continuous callback | 102 | 0.42 | 3.17 | 3.81 | 0 |
| 1024 KiB end continuous paint | 94 | 23.41 | 34.94 | 36.55 | 0 |
| 1024 KiB end dense callback | 102 | 3.04 | 3.96 | 4.70 | 0 |
| 1024 KiB end dense paint | 49 | 29.38 | 35.86 | 36.99 | 0 |
| context | 100 | 31.85 | 46.76 | 47.91 | 0 |
| grip | 100 | 31.61 | 46.93 | 47.93 | 0 |
| quick | 100 | 31.53 | 47.07 | 47.95 | 0 |
| scroll 12.0 px | 901 | 31.39 | 47.12 | 48.50 | 0 |
| scroll 64.0 px | 900 | 31.51 | 47.08 | 48.88 | 0 |

Peak over six samples at five-second intervals, MiB.

| Tabs | Resident | Commit |
|---|---:|---:|
| 1 | 166.9 | 135.9 |
| 10 | 167.7 | 136.9 |
| 30 | 169.9 | 139.6 |
