## 1. Make the existing gate usable

- [x] 1.1 Apply rustfmt to the existing formatting failures and restore coverage for the existing scenarios omitted by the compact Insert and cross-platform updater deltas. Run the formatting check and strict validation of all specs and changes.

## 2. Gate release publication

- [x] 2.1 Call the quality workflow on tag pushes, gate both publishing jobs on its result, preserve signing rehearsals and mirror repair, and update the release runbook. Validate both workflows with actionlint.
- [x] 2.2 Check the job conditions for successful, failed, cancelled, and skipped quality results, main and pull request builds, signing rehearsals, and mirror repair without publishing test assets. Run the local repository quality command.

## Verification

- `actionlint` v1.7.12 passed for both workflows. Local evaluation of their job conditions passed 15 scenarios, including dependency failures and mirror repair dispatched from a tag ref.
- `scripts/check-quality.ps1` passed on Windows with an isolated Cargo output directory. Workspace tests passed 2,488 cases with 5 ignored and 0 failures. Strict OpenSpec validation passed all 123 items.
- No hosted release or OSS upload was performed as part of verification.
