## Context

The built-in writer enumerates definitions in source order. Some readers use that order when displaying footnotes. Dormancy discards preview measurements, and external-change polls use the dirty flag as their only guard against replacing undo history. Linux uses a fixed-width fallback prompt.

## Goals / Non-Goals

Preserve native notes, title metadata, the memory savings of dormant tabs and the disk-identity checks. Avoid source re-parsing, new saved preferences and changes to other exporters or platforms.

## Decisions

- Resolve actual footnote spans while emitting body runs. Assign each label its first-use position in the writer's own definition list. This handles forward references without another Markdown walk. Keep title metadata in core properties and existing cover options.
- Save a versioned list offset before dropping preview rows. Restore it once when the matching list is rebuilt. Keeping the full list alive would defeat dormant-tab memory release.
- Use the existing wrapping and scrollable themed prompt on Linux with translated choices. Keep the native button roles on other platforms and share the existing answer handler.
- Guard both scheduling and applying reloads against pending redo in an unresolved conflict. Blocking all clean reloads with history would change normal file monitoring.

## Risks / Trade-offs

- An obsolete offset could navigate a replacement document. Invalidate on reset and check the version on restoration.
- An explicit conflict can stay open after undo. Keep the original disk identity and require explicit resolution while redo is pending.
- Reader behavior varies. Check package XML and render the reversed-definition fixture with LibreOffice.

## Migration Plan

No data migration is needed. Reverting these code changes restores the previous behavior for future exports and sessions.
