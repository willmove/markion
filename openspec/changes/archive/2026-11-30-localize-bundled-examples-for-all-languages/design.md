## Context

The gallery builds thumbnails from bundled Markdown. Editable drafts keep their source paths so same-directory document links and relative image paths work before the first save.

## Goals / Non-Goals

Keep each gallery edition complete and keep relative document links within that edition.

## Decisions

- Keep Simplified Chinese at the original resource path. Use the existing preference code as the directory name for every other edition. Shared artwork remains under the examples root.
- Use each document's first level-one heading for its card caption and keep the stable filenames for relative links and editor draft identity.
- Reuse the gallery refresh on language changes. Summaries are built on open or language change, leaving the editor's document-version caches intact.

## Risks / Trade-offs

New languages and documents require matching assets. Test discovery through the interface language catalog and verify every edition's index, document names, references, and package hashes.
