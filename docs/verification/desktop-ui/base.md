# Windows · base

All 54 final documents matched exactly. [Raw observations](base.json.gz).
Times in ms. A paint sample represents the input attached to that caret paint. Coalesced events do not produce independent frames. The callback column counts every input.

| Case | N | P50 | P95 | Max | >50 ms |
|---|---:|---:|---:|---:|---:|
| 100 KiB start single callback | 102 | 0.07 | 0.16 | 0.26 | 0 |
| 100 KiB start single paint | 102 | 26.35 | 34.75 | 36.55 | 0 |
| 100 KiB start continuous callback | 102 | 0.07 | 0.38 | 0.54 | 0 |
| 100 KiB start continuous paint | 95 | 20.40 | 33.63 | 34.69 | 0 |
| 100 KiB start dense callback | 102 | 0.29 | 0.47 | 0.61 | 0 |
| 100 KiB start dense paint | 49 | 27.25 | 33.72 | 35.99 | 0 |
| 100 KiB middle single callback | 102 | 0.06 | 0.17 | 0.21 | 0 |
| 100 KiB middle single paint | 102 | 26.64 | 34.63 | 36.62 | 0 |
| 100 KiB middle continuous callback | 102 | 0.07 | 0.32 | 0.58 | 0 |
| 100 KiB middle continuous paint | 96 | 18.95 | 33.60 | 36.62 | 0 |
| 100 KiB middle dense callback | 102 | 0.28 | 0.56 | 0.74 | 0 |
| 100 KiB middle dense paint | 48 | 26.37 | 34.21 | 36.00 | 0 |
| 100 KiB end single callback | 102 | 0.06 | 0.15 | 0.21 | 0 |
| 100 KiB end single paint | 102 | 26.84 | 34.26 | 34.88 | 0 |
| 100 KiB end continuous callback | 102 | 0.07 | 0.33 | 0.44 | 0 |
| 100 KiB end continuous paint | 95 | 19.72 | 33.36 | 34.38 | 0 |
| 100 KiB end dense callback | 102 | 0.34 | 0.54 | 0.60 | 0 |
| 100 KiB end dense paint | 48 | 26.66 | 33.94 | 34.16 | 0 |
| 1024 KiB start single callback | 102 | 0.47 | 1.19 | 1.75 | 0 |
| 1024 KiB start single paint | 102 | 29.90 | 37.66 | 40.89 | 0 |
| 1024 KiB start continuous callback | 102 | 0.46 | 3.38 | 4.03 | 0 |
| 1024 KiB start continuous paint | 94 | 22.96 | 37.02 | 42.59 | 0 |
| 1024 KiB start dense callback | 102 | 3.10 | 3.85 | 7.74 | 0 |
| 1024 KiB start dense paint | 48 | 29.05 | 36.04 | 36.96 | 0 |
| 1024 KiB middle single callback | 102 | 0.44 | 1.00 | 4.29 | 0 |
| 1024 KiB middle single paint | 102 | 30.18 | 37.78 | 38.31 | 0 |
| 1024 KiB middle continuous callback | 102 | 0.44 | 3.10 | 4.20 | 0 |
| 1024 KiB middle continuous paint | 96 | 22.74 | 35.25 | 37.26 | 0 |
| 1024 KiB middle dense callback | 102 | 3.13 | 4.62 | 5.16 | 0 |
| 1024 KiB middle dense paint | 48 | 28.88 | 36.53 | 37.59 | 0 |
| 1024 KiB end single callback | 102 | 0.41 | 1.06 | 1.45 | 0 |
| 1024 KiB end single paint | 102 | 30.78 | 38.10 | 40.85 | 0 |
| 1024 KiB end continuous callback | 102 | 0.42 | 3.17 | 3.74 | 0 |
| 1024 KiB end continuous paint | 96 | 21.50 | 35.77 | 36.99 | 0 |
| 1024 KiB end dense callback | 102 | 3.22 | 4.98 | 5.52 | 0 |
| 1024 KiB end dense paint | 48 | 30.24 | 38.69 | 40.02 | 0 |
| context | 100 | 31.49 | 46.82 | 48.05 | 0 |
| grip | 100 | 31.64 | 47.46 | 48.31 | 0 |
| quick | 100 | 31.73 | 46.50 | 48.07 | 0 |
| scroll 12.0 px | 901 | 31.52 | 46.97 | 48.76 | 0 |
| scroll 64.0 px | 901 | 31.48 | 46.84 | 48.33 | 0 |

Peak over six samples at five-second intervals, MiB.

| Tabs | Resident | Commit |
|---|---:|---:|
| 1 | 167.1 | 136.0 |
| 10 | 168.0 | 137.1 |
| 30 | 170.1 | 139.6 |
