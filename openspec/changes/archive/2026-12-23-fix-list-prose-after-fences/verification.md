# Windows verification

On 2026-12-23 the local Markion 0.8.0 debug build and Winc 0.3.1030 opened the same original 70-line Markdown document. An isolated Markion profile matched the user's rendering preferences and bypassed forwarding to the older running executable. The source SHA-256 was identical before and after inspection.

| Source lines | Winc and expected behavior | Visual Edit | Read | Split Preview |
| --- | --- | --- | --- | --- |
| 13 | The prompt follows the first command block, with the question in bold. | Pass | Pass | Pass |
| 19 | The explanation follows the second command. All three inline code spans render. | Pass | Pass | Pass |
| 48 | The explanation sits between the editor command and the configuration. | Pass | Pass | Pass |
| 49–58 | Eight configuration lines use a single text color. Bash examples retain syntax highlighting. | Pass | Pass | Pass |
| 64 | The restart instruction follows the final command, with emphasis intact. | Pass | Pass | Pass |

Placing the caret at the start of the first continuation and moving it to the next continuation preserved normal editable prose. No changes to the source document were made.

The regression tests first reproduced the merged prose and the unlabelled code colors. Final root-package tests passed with 2,080 passed, 4 ignored and 0 failed. Formatting and strict change validation passed. The build and tests used Rust 1.100.1, locked dependencies and local unoptimized dev/test overrides without debug symbols. No build profile settings changed in the repository.
