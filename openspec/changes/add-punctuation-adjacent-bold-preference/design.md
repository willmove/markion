## Context

The application derives Preview, Read, and Visual Edit from pulldown-cmark events. Visual Edit also parses individual source slices and relies on unchanged byte ranges to map visible text and formatting markers back to the document.

## Goals / Non-Goals

Keep one rule for full, incremental, and background application parses. Match only an exact two-asterisk closing run under the additional punctuation condition.

## Decisions

- Add an opt-in extension to the locked pulldown-cmark version's inline delimiter matcher. It can use the existing delimiter stack, precedence, escape handling, and offsets directly. A source rewrite would need to reconstruct offsets and could change the meaning of the punctuation.
- Load the boolean through the existing General Preferences path and propagate it into document parsing. Clear affected derived state and pending preview jobs when the setting changes. The next render follows the usual versioned cache paths, with incremental region parses and background preview snapshots using the same setting as their document.
- Let the normal strong events drive styling, source mapping, and reveal behavior. Renderers that already consume the application's parsed document can reuse the same interpretation.

## Risks / Trade-offs

- A relaxed closer can also be a standard opener. Restrict the additional match to two available opening asterisks, keep the standard opening behavior when there is no match, and preserve the parser's bounded delimiter search.
- Maintaining a local parser patch adds an upstream update step. Keep the patch limited to the inline parser and retain the pinned upstream source and license.

## Migration Plan

Existing preferences files use the off default when the key is absent. The existing reset action also restores off.
