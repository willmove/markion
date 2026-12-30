# Windows · focus-repeat

All 54 final documents matched exactly. [Raw observations](focus-repeat.json.gz).
Times in ms. A paint sample represents the input attached to that caret paint. Coalesced events do not produce independent frames. The callback column counts every input.

| Case | N | P50 | P95 | Max | >50 ms |
|---|---:|---:|---:|---:|---:|
| 100 KiB start single callback | 102 | 0.07 | 0.20 | 0.35 | 0 |
| 100 KiB start single paint | 102 | 11.48 | 20.19 | 23.77 | 0 |
| 100 KiB start continuous callback | 102 | 0.09 | 0.22 | 0.35 | 0 |
| 100 KiB start continuous paint | 102 | 10.22 | 20.23 | 23.18 | 0 |
| 100 KiB start dense callback | 102 | 0.09 | 0.31 | 0.65 | 0 |
| 100 KiB start dense paint | 84 | 12.02 | 20.73 | 22.23 | 0 |
| 100 KiB middle single callback | 102 | 0.09 | 0.23 | 0.32 | 0 |
| 100 KiB middle single paint | 102 | 12.05 | 20.28 | 21.71 | 0 |
| 100 KiB middle continuous callback | 102 | 0.09 | 0.18 | 0.26 | 0 |
| 100 KiB middle continuous paint | 102 | 5.29 | 10.15 | 20.79 | 0 |
| 100 KiB middle dense callback | 102 | 0.09 | 0.32 | 0.80 | 0 |
| 100 KiB middle dense paint | 88 | 11.94 | 19.99 | 22.84 | 0 |
| 100 KiB end single callback | 102 | 0.09 | 0.20 | 0.23 | 0 |
| 100 KiB end single paint | 102 | 12.47 | 20.36 | 22.14 | 0 |
| 100 KiB end continuous callback | 102 | 0.08 | 0.19 | 0.23 | 0 |
| 100 KiB end continuous paint | 102 | 5.82 | 10.00 | 19.64 | 0 |
| 100 KiB end dense callback | 102 | 0.09 | 0.31 | 0.48 | 0 |
| 100 KiB end dense paint | 89 | 11.95 | 20.35 | 23.01 | 0 |
| 1024 KiB start single callback | 102 | 0.59 | 1.16 | 1.47 | 0 |
| 1024 KiB start single paint | 102 | 15.14 | 23.34 | 25.48 | 0 |
| 1024 KiB start continuous callback | 102 | 0.62 | 1.08 | 1.52 | 0 |
| 1024 KiB start continuous paint | 102 | 11.64 | 21.70 | 25.30 | 0 |
| 1024 KiB start dense callback | 102 | 0.63 | 2.58 | 4.45 | 0 |
| 1024 KiB start dense paint | 90 | 14.15 | 23.32 | 25.65 | 0 |
| 1024 KiB middle single callback | 102 | 0.61 | 1.27 | 1.73 | 0 |
| 1024 KiB middle single paint | 102 | 15.06 | 23.30 | 24.43 | 0 |
| 1024 KiB middle continuous callback | 102 | 0.65 | 1.57 | 2.10 | 0 |
| 1024 KiB middle continuous paint | 102 | 9.53 | 14.54 | 27.46 | 0 |
| 1024 KiB middle dense callback | 102 | 0.60 | 2.81 | 3.20 | 0 |
| 1024 KiB middle dense paint | 91 | 14.96 | 20.71 | 22.06 | 0 |
| 1024 KiB end single callback | 102 | 0.57 | 1.13 | 1.73 | 0 |
| 1024 KiB end single paint | 102 | 16.20 | 22.58 | 26.10 | 0 |
| 1024 KiB end continuous callback | 102 | 0.58 | 1.17 | 1.91 | 0 |
| 1024 KiB end continuous paint | 102 | 10.75 | 16.64 | 21.59 | 0 |
| 1024 KiB end dense callback | 102 | 0.57 | 2.95 | 5.30 | 0 |
| 1024 KiB end dense paint | 93 | 15.76 | 21.30 | 24.68 | 0 |
| context | 100 | 18.30 | 31.13 | 42.52 | 0 |
| grip | 100 | 16.11 | 31.80 | 32.36 | 0 |
| quick | 100 | 15.94 | 31.97 | 32.63 | 0 |
| scroll 12.0 px | 1603 | 15.88 | 31.48 | 34.69 | 0 |
| scroll 64.0 px | 1621 | 15.88 | 31.41 | 38.09 | 0 |

Peak over six samples at five-second intervals, MiB.

| Tabs | Resident | Commit |
|---|---:|---:|
| 1 | 168.4 | 137.5 |
| 10 | 169.4 | 138.7 |
| 30 | 40.3 | 141.4 |
