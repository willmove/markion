## Why

A fresh writer sees small text across a broad column and an unlabeled route to navigation. The tree gives little help locating the open file. The empty document puts templates far from the insertion point. On long documents even an isolated keystroke can cost more than a display interval before the changed frame is visible. Phase six will make these differences observable and measurable on the desktop.

## What Changes

- Improve the initial measure and type sizing while honoring stored preferences.
- Expose Quick Open in the writing window with mode controls and clear selection. Strengthen the active file, document tab, save feedback and empty-document affordances.
- Reduce repeated synchronous work between typing and presentation. Compare externally observed edits and application timings using identical fixtures.
- Provide an opt-in local preview with independent state and a repeatable comparison record.

Non-goals include changing Markdown semantics, replacing the editor, changing the update channel of installed copies, publishing packages or merging branches.

## Capabilities

### New Capabilities

None.

### Modified Capabilities
- `document-typography` — default rendered size.
- `theme-preferences` — fallback and reset semantics for the new size.
- `chrome-platform` — reading width, responsive navigation and empty-page affordances, tab and save feedback.
- `workspace` — active file orientation in the bounded tree.
- `engineering-quality` — verified interactive performance and isolated local comparison.

## Impact

Rust GPUI rendering, editor projection and tests, local macOS tooling and documentation. Keep shared per-version Markdown, text and highlighting caches, bounded file rows and GPUI-free workspace members. No preference schema or release metadata changes.
