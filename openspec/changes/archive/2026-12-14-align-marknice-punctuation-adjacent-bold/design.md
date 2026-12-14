## Context

Markion sends the current Markdown through a protected local document payload. The publishing page uses its own bundled Marked parser and derives rich output from the sanitized themed preview.

## Goals / Non-Goals

Use one preference and retain independent browser sessions. Keep rendering offline and the original Markdown editable.

## Decisions

- Copy the document boolean into the immutable launch snapshot and payload. Apply it before the first browser render. This avoids a second preference and leaves desktop caches and versions untouched.
- Extend Marked's inline emphasis tokenizer in the curated rendering runtime. Use its masked text to identify pairs, then let Marked construct and parse the strong token. Replacing stars in the whole Markdown or generated HTML could change code, escapes or link destinations.
- Keep the existing sanitizer, themes, rich copy and export snapshot path. Source copy reads the unmodified textarea.

## Risks / Trade-offs

- Marked can extend a match across consecutive phrases. Test the exact strong boundaries with punctuation on either side, ordinary emphasis, code and escaped input.
- Browser tabs keep their original preference for their lifetime. Document the relaunch behavior and verify isolation.
