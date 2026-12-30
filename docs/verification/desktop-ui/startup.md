# Startup on Windows

The probe sends a single WM_CHAR to the measured process. Each row uses ten alternating pairs of standard release executables. Fresh starts with a new profile. Repeat uses a fresh roaming profile with the same local cache. Neither run clears the OS file or GPU caches. File uses an explicit file argument. Restore includes nine 100 KiB siblings. The large workspace adds 2,000 notes.

All times are medians from process launch in ms. Title means first observation of the expected window title. Sent means the targeted input was posted, with a 50 ms delay for blank launches only. Edit means the application acknowledged the change through the dirty title. These are observable startup proxies. The first content pixel and the earliest possible editable frame are not independently timed.

| Scenario | Profile | Old title | Sent | Edit | New title | Sent | Edit | Edit change |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| blank | fresh | 167.63 | 218.63 | 243.76 | 172.87 | 223.94 | 248.25 | +1.8% |
| blank | repeat | 167.24 | 218.09 | 239.16 | 167.48 | 218.57 | 241.06 | +0.8% |
| file | fresh | 406.98 | 406.98 | 410.30 | 402.05 | 402.05 | 405.09 | -1.3% |
| file | repeat | 397.52 | 397.52 | 400.66 | 392.70 | 392.70 | 397.74 | -0.7% |
| restore-small | fresh | 212.99 | 212.99 | 246.12 | 212.07 | 212.07 | 246.14 | +0.0% |
| restore-small | repeat | 212.87 | 212.87 | 246.71 | 212.05 | 212.05 | 244.62 | -0.8% |
| restore-large | fresh | 213.77 | 213.77 | 246.93 | 212.58 | 212.58 | 247.62 | +0.3% |
| restore-large | repeat | 212.45 | 212.45 | 247.48 | 211.70 | 211.70 | 245.41 | -0.8% |

## First edit drawn

The optional built-in input profiler records the first caret paint after the posted character. Times refer to the application drawing the edited body, measured against the launch wall clock. This event can precede polling of the dirty title. It leaves initial unedited content and compositor presentation untimed. Missing events stay absent.

| Scenario | Profile | Old N | Old median ms | New N | New median ms |
|---|---|---:|---:|---:|---:|
| blank | fresh | 10 | 243.89 | 10 | 246.94 |
| blank | repeat | 10 | 239.63 | 10 | 241.32 |
| file | fresh | 10 | 408.64 | 10 | 403.62 |
| file | repeat | 10 | 399.98 | 10 | 396.68 |
| restore-small | fresh | 10 | 246.47 | 10 | 246.58 |
| restore-small | repeat | 10 | 246.38 | 10 | 243.99 |
| restore-large | fresh | 10 | 247.12 | 10 | 246.91 |
| restore-large | repeat | 10 | 247.06 | 10 | 244.89 |

[Raw timings](startup.json.gz)

Executable sizes were 75,687,936 and 76,504,064 bytes (+1.08%).
