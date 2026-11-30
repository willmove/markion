## Context

Both Help menus dispatch one gallery action. The gallery builds each thumbnail from its source Markdown, and editor drafts retain that source path to resolve relative links and images.

## Goals / Non-Goals

Keep the gallery and the drafts it opens in the same edition. The existing document ownership, autosave, and derived-state caching rules still apply.

## Decisions

- Store the English Markdown under `assets/examples/en` and keep the existing paths for the Chinese collection. Using the same document filenames in separate directories preserves relative Markdown navigation and gives each edition a distinct draft identity.
- Select the collection with the active language on gallery open. If the language changes while the gallery is visible, rebuild its summaries from the selected files. Previously opened drafts keep their source paths, text, and document versions.
- Reuse the bundled image through the relative path from the English guide. The entire examples tree is portable and already included by the packager, so no resource manifest or settings migration is needed.

## Risks / Trade-offs

A new guide or template can leave one edition incomplete. Compare the filenames of the two editions and check each index and its local references before verifying packaged file hashes.
