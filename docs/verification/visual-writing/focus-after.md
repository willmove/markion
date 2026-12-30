# Windows · focus-after

All 54 final documents matched exactly. [Raw observations](focus-after.json.gz).
Times in ms. A paint sample represents the input attached to that caret paint. Coalesced events do not produce independent frames. The callback column counts every input.

| Case | N | P50 | P95 | Max | >50 ms |
|---|---:|---:|---:|---:|---:|
| 100 KiB start single callback | 102 | 0.07 | 0.19 | 0.30 | 0 |
| 100 KiB start single paint | 102 | 10.81 | 20.19 | 29.18 | 0 |
| 100 KiB start continuous callback | 102 | 0.07 | 0.17 | 0.20 | 0 |
| 100 KiB start continuous paint | 102 | 10.37 | 19.55 | 21.12 | 0 |
| 100 KiB start dense callback | 102 | 0.07 | 0.29 | 0.43 | 0 |
| 100 KiB start dense paint | 85 | 10.96 | 20.24 | 21.13 | 0 |
| 100 KiB middle single callback | 102 | 0.06 | 0.14 | 0.15 | 0 |
| 100 KiB middle single paint | 102 | 11.70 | 20.17 | 21.72 | 0 |
| 100 KiB middle continuous callback | 102 | 0.07 | 0.13 | 0.26 | 0 |
| 100 KiB middle continuous paint | 102 | 4.96 | 9.22 | 21.46 | 0 |
| 100 KiB middle dense callback | 102 | 0.06 | 0.28 | 0.39 | 0 |
| 100 KiB middle dense paint | 87 | 11.59 | 19.58 | 22.04 | 0 |
| 100 KiB end single callback | 102 | 0.06 | 0.13 | 0.20 | 0 |
| 100 KiB end single paint | 102 | 11.71 | 19.62 | 21.84 | 0 |
| 100 KiB end continuous callback | 102 | 0.07 | 0.17 | 0.18 | 0 |
| 100 KiB end continuous paint | 102 | 4.18 | 8.25 | 19.32 | 0 |
| 100 KiB end dense callback | 102 | 0.06 | 0.27 | 0.36 | 0 |
| 100 KiB end dense paint | 85 | 11.38 | 19.78 | 21.13 | 0 |
| 1024 KiB start single callback | 102 | 0.47 | 0.96 | 1.23 | 0 |
| 1024 KiB start single paint | 102 | 13.33 | 20.60 | 22.58 | 0 |
| 1024 KiB start continuous callback | 102 | 0.48 | 1.07 | 2.29 | 0 |
| 1024 KiB start continuous paint | 102 | 11.90 | 22.02 | 23.96 | 0 |
| 1024 KiB start dense callback | 102 | 0.46 | 1.80 | 2.39 | 0 |
| 1024 KiB start dense paint | 89 | 13.27 | 20.32 | 21.94 | 0 |
| 1024 KiB middle single callback | 102 | 0.43 | 0.76 | 1.23 | 0 |
| 1024 KiB middle single paint | 102 | 13.34 | 21.54 | 24.00 | 0 |
| 1024 KiB middle continuous callback | 102 | 0.45 | 0.83 | 1.21 | 0 |
| 1024 KiB middle continuous paint | 102 | 6.72 | 9.49 | 20.96 | 0 |
| 1024 KiB middle dense callback | 102 | 0.41 | 2.04 | 2.93 | 0 |
| 1024 KiB middle dense paint | 88 | 13.12 | 21.27 | 22.96 | 0 |
| 1024 KiB end single callback | 102 | 0.40 | 0.98 | 1.18 | 0 |
| 1024 KiB end single paint | 102 | 13.90 | 21.98 | 24.24 | 0 |
| 1024 KiB end continuous callback | 102 | 0.45 | 0.75 | 1.23 | 0 |
| 1024 KiB end continuous paint | 102 | 7.28 | 10.68 | 13.37 | 0 |
| 1024 KiB end dense callback | 102 | 0.39 | 2.10 | 2.55 | 0 |
| 1024 KiB end dense paint | 88 | 11.92 | 20.92 | 23.36 | 0 |
| context | 100 | 16.03 | 31.27 | 32.13 | 0 |
| grip | 100 | 15.94 | 31.79 | 31.91 | 0 |
| quick | 100 | 15.85 | 31.53 | 32.25 | 0 |
| scroll 12.0 px | 1607 | 15.83 | 31.62 | 32.74 | 0 |
| scroll 64.0 px | 1602 | 15.80 | 31.57 | 32.58 | 0 |

Peak over six samples at five-second intervals, MiB.

| Tabs | Resident | Commit |
|---|---:|---:|
| 1 | 167.3 | 136.5 |
| 10 | 21.2 | 137.6 |
| 30 | 39.3 | 140.3 |
