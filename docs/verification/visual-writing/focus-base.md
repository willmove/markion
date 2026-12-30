# Windows · focus-base

All 54 final documents matched exactly. [Raw observations](focus-base.json.gz).
Times in ms. A paint sample represents the input attached to that caret paint. Coalesced events do not produce independent frames. The callback column counts every input.

| Case | N | P50 | P95 | Max | >50 ms |
|---|---:|---:|---:|---:|---:|
| 100 KiB start single callback | 102 | 0.06 | 0.18 | 0.25 | 0 |
| 100 KiB start single paint | 102 | 25.40 | 34.48 | 36.89 | 0 |
| 100 KiB start continuous callback | 102 | 0.07 | 0.38 | 0.51 | 0 |
| 100 KiB start continuous paint | 93 | 19.70 | 33.65 | 34.64 | 0 |
| 100 KiB start dense callback | 102 | 0.32 | 0.61 | 0.82 | 0 |
| 100 KiB start dense paint | 48 | 26.73 | 34.14 | 34.63 | 0 |
| 100 KiB middle single callback | 102 | 0.06 | 0.15 | 0.20 | 0 |
| 100 KiB middle single paint | 102 | 26.11 | 34.41 | 36.03 | 0 |
| 100 KiB middle continuous callback | 102 | 0.07 | 0.36 | 0.64 | 0 |
| 100 KiB middle continuous paint | 96 | 19.06 | 33.39 | 34.54 | 0 |
| 100 KiB middle dense callback | 102 | 0.29 | 0.56 | 0.76 | 0 |
| 100 KiB middle dense paint | 48 | 27.73 | 34.21 | 34.78 | 0 |
| 100 KiB end single callback | 102 | 0.06 | 0.16 | 0.24 | 0 |
| 100 KiB end single paint | 102 | 26.24 | 34.30 | 35.04 | 0 |
| 100 KiB end continuous callback | 102 | 0.06 | 0.34 | 0.61 | 0 |
| 100 KiB end continuous paint | 96 | 18.28 | 33.14 | 36.12 | 0 |
| 100 KiB end dense callback | 102 | 0.29 | 0.55 | 0.60 | 0 |
| 100 KiB end dense paint | 48 | 24.33 | 33.78 | 34.77 | 0 |
| 1024 KiB start single callback | 102 | 0.49 | 1.04 | 1.49 | 0 |
| 1024 KiB start single paint | 102 | 30.80 | 38.12 | 41.81 | 0 |
| 1024 KiB start continuous callback | 102 | 0.47 | 3.40 | 4.43 | 0 |
| 1024 KiB start continuous paint | 94 | 23.59 | 35.60 | 36.87 | 0 |
| 1024 KiB start dense callback | 102 | 3.12 | 4.79 | 5.47 | 0 |
| 1024 KiB start dense paint | 48 | 29.55 | 36.34 | 37.02 | 0 |
| 1024 KiB middle single callback | 102 | 0.44 | 0.85 | 1.24 | 0 |
| 1024 KiB middle single paint | 102 | 30.50 | 39.01 | 41.43 | 0 |
| 1024 KiB middle continuous callback | 102 | 0.45 | 3.36 | 4.02 | 0 |
| 1024 KiB middle continuous paint | 96 | 21.43 | 35.70 | 37.39 | 0 |
| 1024 KiB middle dense callback | 102 | 3.06 | 4.77 | 5.67 | 0 |
| 1024 KiB middle dense paint | 48 | 31.76 | 37.84 | 39.90 | 0 |
| 1024 KiB end single callback | 102 | 0.37 | 0.99 | 1.12 | 0 |
| 1024 KiB end single paint | 102 | 31.60 | 38.63 | 41.10 | 0 |
| 1024 KiB end continuous callback | 102 | 0.43 | 3.38 | 4.89 | 0 |
| 1024 KiB end continuous paint | 95 | 23.20 | 35.51 | 41.92 | 0 |
| 1024 KiB end dense callback | 102 | 3.02 | 4.46 | 4.84 | 0 |
| 1024 KiB end dense paint | 48 | 29.41 | 36.25 | 37.61 | 0 |
| context | 100 | 31.63 | 46.80 | 48.08 | 0 |
| grip | 100 | 31.48 | 46.81 | 48.28 | 0 |
| quick | 100 | 31.37 | 46.96 | 47.96 | 0 |
| scroll 12.0 px | 900 | 31.47 | 47.00 | 49.05 | 0 |
| scroll 64.0 px | 900 | 31.53 | 46.90 | 48.62 | 0 |

Peak over six samples at five-second intervals, MiB.

| Tabs | Resident | Commit |
|---|---:|---:|
| 1 | 166.7 | 135.8 |
| 10 | 167.6 | 137.0 |
| 30 | 171.5 | 141.3 |
