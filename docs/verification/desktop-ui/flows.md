# Scripted desktop tasks

Both revisions used the [same synthetic document](sample.md), a GPUI test window at 1180 × 760 and ten repetitions per task. Durations are medians in milliseconds. First measures through completion of the first host action and the ensuing test frame. Total includes the remaining actions and their frames. The test clock measures wall time. These numbers exclude pointer travel, decision time, native frame pacing and OS input delivery.

The scripts invoked the existing mode commands on the baseline and the new direct control handler on the candidate. Copy starts at the body context menu. Conversion starts at the grip. Table insertion goes through Insert. Find invokes the shared Find command. Each assertion checks the final mode, exact clipboard text, heading, new table plus preserved prose or open Find panel as appropriate. The two document changes also check for one undo entry. A failed assertion counts as a scripted error.

| Task | First, old | Total, old | Errors | First, new | Total, new | Errors |
|---|---:|---:|---:|---:|---:|---:|
| Read, return | 0.83 | 2.08 | 0/10 | 0.86 | 2.12 | 0/10 |
| Copy selection | 1.53 | 2.56 | 0/10 | 1.31 | 2.42 | 0/10 |
| Change to H2 | 1.40 | 3.23 | 0/10 | 1.43 | 3.20 | 0/10 |
| Insert table | 1.59 | 5.20 | 0/10 | 1.29 | 4.71 | 0/10 |
| Find | 1.39 | 1.40 | 0/10 | 1.28 | 1.28 | 0/10 |

The actionable differences are the visible Read and Return controls, Copy as the first eligible selection command, H6 on the handle, and Find under Edit. The structural actions still have a direct entry at the block handle. Converting a paragraph from the text context menu now requires opening its named submenu.

Test automation only. **No human participant sessions were conducted.** First-click accuracy, human completion time and accidental actions are unmeasured. [Baseline samples](base-flows.json) · [Candidate samples](final-flows.json).

The comparison uses the final reading alignment fix. The [earlier candidate samples](candidate-flows.json) are retained separately.
